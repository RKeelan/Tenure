//! The document of a synthetic city: it loads, has exactly the features its size gives, and has no
//! findings in any tier of validation with its ruleset.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use tenure_core::document::ParsedDocument;
use tenure_core::layers::holdings::{Holder, HoldingObject, Party};
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::random::{Seed, fnv1a_64};
use tenure_core::ruleset::Ruleset;
use tenure_core::validate::validate;
use tenure_gen::synthetic::{Files, Size, city, ruleset};

fn load(files: Files) -> Layers {
    let document = ParsedDocument::from_files(files, &LAYERS);
    let mut document = document.unwrap_or_else(|error| panic!("{error}"));
    Layers::load(&mut document).unwrap_or_else(|error| panic!("{error}"))
}

/// The number of features of each kind that the design's ceiling counts, and those that follow from
/// them.
fn counts(layers: &Layers) -> [(&'static str, usize); 12] {
    let physical = &layers.physical;
    let kinds = layers.establishments.iter().map(|establishment| {
        let (_, row) = layers.establishments.get(establishment).unwrap();
        row.kind
    });
    let markets = kinds.filter(|kind| kind.as_str() == "market").count();
    [
        ("nodes", physical.streets.nodes.len()),
        ("segments", physical.streets.segments.len()),
        ("city blocks", physical.cadastre.city_blocks.len()),
        ("parcels", physical.cadastre.parcels.len()),
        ("buildings and market places", physical.structures.len()),
        ("dwellings", layers.dwellings.len()),
        ("workshops", layers.establishments.len() - markets),
        ("wells and markets", physical.water.len() + markets),
        ("holdings", layers.holdings.len()),
        ("rural units", layers.region.rural_units.len()),
        ("routes", layers.region.routes.len()),
        ("gateways", layers.region.gateways.len()),
    ]
}

/// The counts of the design's ceiling, divided by `by`, but for the gateways and the one city block
/// in 10,001 that is not divided.
fn expected(by: usize) -> [(&'static str, usize); 12] {
    [
        ("nodes", 20_000 / by),
        ("segments", 30_000 / by),
        ("city blocks", 10_000 / by + 1),
        ("parcels", 100_000 / by),
        ("buildings and market places", 60_100 / by),
        ("dwellings", 80_000 / by),
        ("workshops", 20_000 / by),
        ("wells and markets", 3_000 / by),
        ("holdings", 155_000 / by),
        ("rural units", 10_000 / by),
        ("routes", 10_000 / by),
        ("gateways", 8),
    ]
}

/// Checks that a city has no findings with the ruleset for `seed`, or fails with how many there are
/// of each code and the first messages.
fn assert_valid(layers: &Layers, seed: Seed) {
    let ruleset = Ruleset::from_files(ruleset(seed)).unwrap_or_else(|error| panic!("{error}"));
    let findings = validate(layers, Some(&ruleset));
    let mut codes: BTreeMap<&str, usize> = BTreeMap::new();
    for finding in &findings {
        *codes.entry(finding.code).or_default() += 1;
    }
    let messages = findings.iter().map(|finding| finding.message.as_str());
    let first: Vec<&str> = messages.take(5).collect();
    assert!(findings.is_empty(), "{codes:#?}\n{first:#?}");
}

#[test]
fn a_tenth_of_the_ceiling_has_a_tenth_of_everything_and_is_valid() {
    for seed in [Seed(1), Seed(2)] {
        let layers = load(city(seed, &Size::tenth()));
        assert_eq!(counts(&layers), expected(10));
        assert_valid(&layers, seed);
    }
}

#[test]
#[ignore = "a city at the design's ceiling, for the nightly run"]
fn the_ceiling_has_everything_the_design_counts_and_is_valid() {
    let layers = load(city(Seed(1), &Size::ceiling()));
    assert_eq!(counts(&layers), expected(1));
    assert_valid(&layers, Seed(1));
}

#[test]
fn the_seed_decides_every_byte() {
    let files = city(Seed(1), &Size::tenth());
    assert_eq!(files, city(Seed(1), &Size::tenth()));
    assert_ne!(files, city(Seed(2), &Size::tenth()));
}

/// The hash of the files for one seed, which is the same on every platform. Change it only with a
/// change that is meant to alter every city made, since measurements from before and after one
/// can't be compared.
#[test]
fn the_files_for_a_seed_are_the_ones_expected() {
    let mut bytes = Vec::new();
    for (name, contents) in city(Seed(1), &Size::tenth()) {
        bytes.extend(name.into_bytes());
        bytes.push(0);
        bytes.extend(contents);
        bytes.push(0);
    }
    assert_eq!(format!("{:016x}", fnv1a_64(&bytes)), "3baa3c901617329a");
}

#[test]
fn each_house_has_one_open_holding_and_no_loft_is_held() {
    let layers = load(city(Seed(3), &Size::tenth()));
    let mut held = BTreeSet::new();
    for holding in layers.holdings.iter() {
        let (_, row) = layers.holdings.get(holding).unwrap();
        if let HoldingObject::Dwelling(dwelling) = row.object {
            assert!(matches!(row.holder, Holder::Open(_)));
            assert!(held.insert(dwelling), "a dwelling is held twice");
        }
    }
    let mut lofts = 0;
    for dwelling in layers.dwellings.iter() {
        let (_, row) = layers.dwellings.get(dwelling).unwrap();
        let loft = row.share.as_str() == "loft";
        assert_eq!(held.contains(&dwelling), !loft);
        lofts += usize::from(loft);
    }
    assert_eq!((held.len(), lofts), (6_000, 2_000));
}

#[test]
fn three_houses_in_four_are_leased_from_the_lord_who_holds_the_parcel() {
    let layers = load(city(Seed(3), &Size::tenth()));
    let holdings = &layers.holdings;
    let mut freehold = 0;
    let mut leased = BTreeMap::new();
    for holding in holdings.iter() {
        let (_, row) = holdings.get(holding).unwrap();
        let HoldingObject::Dwelling(dwelling) = row.object else {
            continue;
        };
        let Some(landlord) = row.held_of else {
            assert_eq!(row.tenure.as_str(), "freehold");
            freehold += 1;
            continue;
        };
        assert_eq!(row.tenure.as_str(), "lease");
        let (_, landlord) = holdings.get(landlord).unwrap();
        let (_, dwelling) = layers.dwellings.get(dwelling).unwrap();
        let (_, building) = layers.physical.structures.get(dwelling.structure).unwrap();
        assert_eq!(landlord.object, HoldingObject::Parcel(building.parcel));
        assert_eq!(landlord.tenure.as_str(), "freehold");
        let Holder::Party(Party::Actor(lord)) = landlord.holder else {
            panic!("no lord holds the parcel of a leased house");
        };
        let lord = layers.actors.actors.id(lord).unwrap().as_str();
        *leased.entry(lord).or_insert(0) += 1;
    }
    assert_eq!(freehold, 1_500);
    assert_eq!(leased.len(), 10);
    assert!(leased.values().all(|houses| *houses == 450), "{leased:?}");
}

/// The features of a layer, as JSON.
fn features(files: &Files, layer: &str) -> Vec<Value> {
    files[&format!("authored/{layer}.jsonl")]
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice(line).unwrap())
        .collect()
}

/// How many there are of each.
fn tally<'a>(keys: impl Iterator<Item = &'a str>) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    for key in keys {
        *counts.entry(key).or_default() += 1;
    }
    counts
}

#[test]
fn homes_and_trades_have_exactly_their_shares_for_any_seed() {
    for seed in [Seed(1), Seed(2), Seed(3)] {
        let files = city(seed, &Size::tenth());
        let mut buildings = features(&files, "structures");
        buildings.retain(|building| building["kind"] != "market-place");
        for thousand in buildings.chunks(1000) {
            let types = thousand
                .iter()
                .map(|building| building["kind"].as_str().unwrap());
            let expected = [
                ("cottage", 300),
                ("great-house", 20),
                ("row-house", 600),
                ("town-house", 80),
            ];
            assert_eq!(tally(types), BTreeMap::from(expected));
        }

        let holdings = features(&files, "holdings");
        let houses = holdings
            .iter()
            .filter(|holding| holding.get("dwelling").is_some());
        let classes = houses.map(|house| {
            house
                .get("class")
                .map_or("not given", |class| class.as_str().unwrap())
        });
        let expected = [
            ("craftsman", 1_620),
            ("journeyman", 1_080),
            ("labourer", 1_350),
            ("merchant", 432),
            ("not given", 600),
            ("notable", 108),
            ("poor", 810),
        ];
        assert_eq!(tally(classes), BTreeMap::from(expected));

        let establishments = features(&files, "establishments");
        let kinds = establishments
            .iter()
            .map(|establishment| establishment["kind"].as_str().unwrap());
        let workshops = tally(kinds.filter(|kind| *kind != "market"));
        assert_eq!(workshops.len(), 20);
        assert!(
            workshops.values().all(|count| *count == 100),
            "{workshops:?}"
        );
    }
}

#[test]
fn the_streets_and_heights_reach_the_edges_of_the_plane() {
    let size = Size::tenth();
    let files = city(Seed(1), &size);
    for layer in ["street-nodes", "spot-heights"] {
        let points: Vec<(i64, i64)> = features(&files, layer)
            .iter()
            .map(|feature| {
                let at = |axis: usize| feature["at"][axis].as_i64().unwrap();
                (at(0), at(1))
            })
            .collect();
        let edge = i64::from(size.plane);
        assert_eq!(points.iter().min(), Some(&(0, 0)), "{layer}");
        assert_eq!(points.iter().max(), Some(&(edge, edge)), "{layer}");
        let within = |n: i64| (0..=edge).contains(&n);
        assert!(points.iter().all(|(x, y)| within(*x) && within(*y)));
    }
}

#[test]
#[should_panic(expected = "no fields round it")]
fn a_town_that_fills_the_city_is_refused() {
    let size = Size {
        town_rows: 19,
        ..Size::tenth()
    };
    let _ = city(Seed(1), &size);
}

#[test]
#[should_panic(expected = "too small for the streets and lots of the fields")]
fn a_plane_too_small_for_its_fields_is_refused() {
    let size = Size {
        plane: 22_000,
        ..Size::tenth()
    };
    let _ = city(Seed(1), &size);
}

#[test]
#[should_panic(expected = "at least one rural unit")]
fn a_city_without_rural_units_is_refused() {
    let size = Size {
        rural_units: 0,
        ..Size::tenth()
    };
    let _ = city(Seed(1), &size);
}

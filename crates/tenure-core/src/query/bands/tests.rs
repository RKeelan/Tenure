//! Tests of the bands of wealth, over small cities built here and the fixture ruleset, in which a
//! notable is rich, an artisan middling, a poor household and a labourer poor, the crown rich and a
//! guild without a band.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::*;
use crate::document::ParsedDocument;
use crate::layers::LAYERS;

fn ruleset() -> Ruleset {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ruleset");
    Ruleset::read_dir(&root).unwrap()
}

/// The band of one building, `shop`, on the parcel `lot`: a house, or if it has no dwellings, a
/// market hall, which can have none. It has a dwelling of each of `areas`, `home-0` onwards, and
/// `holdings` gives the fields of each holding but its tenure.
fn band(areas: &[u32], holdings: &[Value]) -> Option<String> {
    let kind = if areas.is_empty() {
        "market-hall"
    } else {
        "house"
    };
    band_of_kind(kind, areas, holdings)
}

/// The band of such a building of the kind `kind`.
fn band_of_kind(kind: &str, areas: &[u32], holdings: &[Value]) -> Option<String> {
    bands_of(&[("shop", kind)], areas, holdings).remove("shop")
}

/// The bands of `buildings`, each given by its identifier and kind, on the parcel `lot`. The
/// dwellings are in `shop`.
fn bands_of(
    buildings: &[(&str, &str)],
    areas: &[u32],
    holdings: &[Value],
) -> BTreeMap<String, String> {
    let square = json!([[0, 0], [100, 0], [100, 100], [0, 100]]);
    let mut layers = BTreeMap::from([
        ("city-blocks", vec![json!({"id": "block", "ring": square})]),
        (
            "parcels",
            vec![json!({"id": "lot", "city_block": "block", "ring": square})],
        ),
        (
            "structures",
            buildings
                .iter()
                .map(|(id, kind)| {
                    json!({"id": id, "parcel": "lot", "kind": kind, "roof": "slate",
                        "wall": "stone", "height": 600, "footprint": square})
                })
                .collect(),
        ),
        (
            "actors",
            vec![
                json!({"id": "crown", "kind": "crown"}),
                json!({"id": "weavers", "kind": "guild"}),
            ],
        ),
        (
            "households",
            vec![
                json!({"id": "garrison", "kind": "garrison", "keeper": "crown"}),
                json!({"id": "widow", "class": "poor"}),
            ],
        ),
    ]);
    let homes = areas.iter().enumerate().map(|(i, area)| {
        json!({"id": format!("home-{i}"), "structure": "shop", "share": "room",
            "floor_area": area})
    });
    layers.insert("dwellings", homes.collect());
    let holdings = holdings.iter().enumerate().map(|(i, holding)| {
        let mut holding = holding.clone();
        if holding["id"].is_null() {
            holding["id"] = format!("holding-{i}").into();
        }
        holding["tenure"] = "burgage".into();
        holding
    });
    layers.insert("holdings", holdings.collect());

    let files = layers.into_iter().map(|(layer, rows)| {
        let mut rows = rows;
        rows.sort_by_key(|row| row["id"].as_str().unwrap().to_owned());
        let lines = rows.into_iter().map(|mut row| {
            row["status"] = "canon".into();
            format!("{row}\n")
        });
        let lines: String = lines.collect();
        (format!("authored/{layer}.jsonl"), lines.into_bytes())
    });
    let files: BTreeMap<_, _> = files.collect();
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    let layers = Layers::load(&mut document).unwrap();
    let bands = starting_bands(&layers, &ruleset()).into_iter();
    bands
        .map(|(id, band)| (id.to_string(), band.to_string()))
        .collect()
}

/// The holding of the dwelling `home` by a household of `class` that lives in it.
fn lived_in(home: usize, class: &str) -> Value {
    json!({"dwelling": format!("home-{home}"), "owner_kind": "tenant", "class": class})
}

#[test]
fn a_building_with_no_dwelling_shows_its_holder() {
    for (holding, expected) in [
        (json!({"holder": "crown"}), Some("rich")),
        (json!({"holder": "weavers"}), None),
        (json!({"holder": "widow"}), Some("poor")),
        (json!({"holder": "garrison"}), Some("rich")),
        (
            json!({"owner_kind": "private-landlord", "class": "artisan"}),
            Some("middling"),
        ),
        (json!({"owner_kind": "owner-occupied"}), None),
    ] {
        let mut holding = holding;
        holding["parcel"] = "lot".into();
        assert_eq!(
            band(&[], &[holding.clone()]).as_deref(),
            expected,
            "{holding}"
        );
    }
    assert_eq!(band(&[], &[]), None);
}

#[test]
fn a_building_shows_its_residents_whoever_holds_it() {
    let lot = json!({"parcel": "lot", "holder": "crown"});
    let widow = json!({"dwelling": "home-0", "holder": "widow"});
    assert_eq!(band(&[50], &[lot, widow]).as_deref(), Some("poor"));
}

#[test]
fn the_band_with_the_most_floor_area_shows_and_the_poorer_on_a_tie() {
    let homes = [
        lived_in(0, "notable"),
        lived_in(1, "poor"),
        lived_in(2, "labourer"),
    ];
    for (areas, expected) in [
        ([50, 20, 20], "rich"),
        ([40, 20, 20], "poor"),
        ([30, 20, 20], "poor"),
    ] {
        assert_eq!(band(&areas, &homes).as_deref(), Some(expected), "{areas:?}");
    }
}

#[test]
fn a_home_without_a_holding_shows_the_occupier_of_its_parcel() {
    for (holding, expected) in [
        (
            json!({"owner_kind": "owner-occupied", "class": "notable"}),
            Some("rich"),
        ),
        (
            json!({"owner_kind": "private-landlord", "class": "notable"}),
            None,
        ),
        (json!({"holder": "widow"}), Some("poor")),
        (json!({"holder": "crown"}), None),
    ] {
        let mut holding = holding;
        holding["parcel"] = "lot".into();
        assert_eq!(
            band(&[50], &[holding.clone()]).as_deref(),
            expected,
            "{holding}"
        );
    }
    assert_eq!(band(&[50], &[]), None);
}

#[test]
fn a_house_without_dwellings_shows_only_a_household_known_to_live_there() {
    // The bands of a great house, which can have dwellings, and of a shed, which cannot.
    for (holding, house, shed) in [
        (
            json!({"owner_kind": "owner-occupied", "class": "notable"}),
            Some("rich"),
            Some("rich"),
        ),
        (json!({"holder": "widow"}), Some("poor"), Some("poor")),
        (json!({"holder": "garrison"}), Some("rich"), Some("rich")),
        (
            json!({"owner_kind": "private-landlord", "class": "notable"}),
            None,
            Some("rich"),
        ),
        (json!({"holder": "crown"}), None, Some("rich")),
    ] {
        let mut holding = holding;
        holding["parcel"] = "lot".into();
        for (kind, expected) in [("great-house", house), ("shed", shed)] {
            let found = band_of_kind(kind, &[], &[holding.clone()]);
            assert_eq!(found.as_deref(), expected, "{kind} {holding}");
        }
    }
}

#[test]
fn a_household_with_a_home_does_not_live_in_a_house_without_dwellings_too() {
    let bands = bands_of(
        &[("great", "great-house"), ("shop", "house")],
        &[50],
        &[
            json!({"parcel": "lot", "holder": "widow"}),
            json!({"dwelling": "home-0", "holder": "widow"}),
        ],
    );
    assert_eq!(bands, BTreeMap::from([("shop".into(), "poor".into())]));
}

#[test]
fn a_household_lives_in_one_home_however_many_it_holds() {
    let widow = |home: usize| json!({"dwelling": format!("home-{home}"), "holder": "widow"});
    let homes = [widow(0), widow(1), lived_in(2, "notable")];
    assert_eq!(band(&[20, 90, 30], &homes).as_deref(), Some("rich"));

    let lot = json!({"parcel": "lot", "owner_kind": "owner-occupied", "class": "notable"});
    let homes = [lot, lived_in(2, "poor")];
    assert_eq!(band(&[20, 90, 30], &homes).as_deref(), Some("poor"));
}

#[test]
fn the_bottom_of_a_chain_of_holdings_counts() {
    let chain = [
        json!({"id": "above", "parcel": "lot", "holder": "widow"}),
        json!({"id": "below", "parcel": "lot", "held_of": "above",
            "owner_kind": "owner-occupied", "class": "notable"}),
    ];
    for areas in [&[][..], &[50]] {
        assert_eq!(band(areas, &chain).as_deref(), Some("rich"));
    }
}

#[test]
fn a_home_of_unknown_band_gives_way_to_the_others() {
    let landlord = json!({"dwelling": "home-0", "owner_kind": "private-landlord",
        "class": "notable"});
    let homes = [landlord, lived_in(1, "artisan")];
    assert_eq!(band(&[90, 10], &homes).as_deref(), Some("middling"));
}

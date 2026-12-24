//! Tests of tier 2, topology.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use super::*;
use crate::document::{FeatureTable, Frame, Status};
use crate::geom::Point;
use crate::layers::Layers;
use crate::layers::actors::{PersonRow, PersonStatus, Relation, Sex};
use crate::layers::cadastre::{CityBlockRow, ParcelRow, PointWork};
use crate::layers::dwellings::DwellingRow;
use crate::layers::establishments::{OpenOperator, Operator, Premises};
use crate::layers::finishes::FinishRow;
use crate::layers::fortifications::FortificationShape;
use crate::layers::gazetteer::Named;
use crate::layers::holdings::{Holder, HoldingObject, Party};
use crate::layers::position::{Position, Side, Span};
use crate::layers::region::{LandArea, RuralPeople, RuralStanding, TractRow, TractWork};
use crate::layers::streets::StreetSegmentRow;
use crate::ruleset::Ruleset;
use crate::table::Columns;
use crate::validate::tests::{
    NO_KEYS, Sequence, VALID, edit, exact, fixture_ruleset, id, revalidate_with, summary,
    with_files,
};
use crate::validate::{Change, Validation};

/// The upper layers of a small city on the valid city of the framework's tests, with a city
/// block divided into authored parcels and a generation of a parcel, a structure and a dwelling.
/// It has no topological faults.
const UPPER: [(&str, &str); 18] = [
    (
        "authored/city-blocks.jsonl",
        "{\"id\":\"block\",\"status\":\"canon\",\"generation\":1,\"ring\":[[50,0],[90,0],[90,90]]}\n",
    ),
    (
        "generated/blocks/block.jsonl",
        concat!(
            "{\"id\":\"block-g1-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"block\",\"ring\":[[70,20],[90,20],[90,90]]}\n",
            "{\"id\":\"block-g1-1\",\"layer\":\"structures\",\"status\":\"generated\",\"parcel\":\"block-g1-0\",\"kind\":\"house\",\"height\":300,\"footprint\":[[72,22],[90,22],[90,85]]}\n",
            "{\"id\":\"block-g1-2\",\"layer\":\"dwellings\",\"status\":\"generated\",\"structure\":\"block-g1-1\",\"share\":\"room\",\"floor_area\":4}\n",
            "{\"id\":\"block-g1-3\",\"layer\":\"establishments\",\"status\":\"generated\",\"kind\":\"bakery\",\"structure\":\"block-g1-1\",\"tenure\":\"lease\",\"owner_kind\":\"owner-occupied\"}\n",
        ),
    ),
    (
        "authored/rural-units.jsonl",
        "{\"id\":\"vale\",\"status\":\"canon\",\"households\":10,\"land\":[{\"kind\":\"arable\",\"area\":1000},{\"kind\":\"meadow\",\"area\":500}]}\n",
    ),
    (
        "authored/gateways.jsonl",
        "{\"id\":\"landing\",\"status\":\"canon\",\"node\":\"a\",\"kind\":\"river-port\"}\n",
    ),
    (
        "authored/route-legs.jsonl",
        "{\"id\":\"track\",\"status\":\"canon\",\"kind\":\"road\",\"length\":100}\n",
    ),
    (
        "authored/routes.jsonl",
        "{\"id\":\"vale-road\",\"status\":\"canon\",\"rural_unit\":\"vale\",\"gateway\":\"landing\",\"legs\":[\"track\"]}\n",
    ),
    (
        "authored/channels.jsonl",
        concat!(
            "{\"id\":\"leat\",\"status\":\"canon\",\"kind\":\"canal\",\"fed_by\":[\"spring\"],\"fed_by_water\":[\"brook\"],\"waters\":[\"vale\"],\"feeds\":[\"pond\"]}\n",
            "{\"id\":\"spring\",\"status\":\"canon\",\"kind\":\"spring\"}\n",
        ),
    ),
    (
        "authored/dwellings.jsonl",
        "{\"id\":\"house-floor\",\"status\":\"canon\",\"structure\":\"house\",\"share\":\"floor\",\"floor_area\":6}\n",
    ),
    (
        "authored/actors.jsonl",
        concat!(
            "{\"id\":\"abbey\",\"status\":\"canon\",\"kind\":\"abbey\",\"overlord\":\"lord\",\"jurisdiction\":[\"town\",\"vale\"]}\n",
            "{\"id\":\"lord\",\"status\":\"canon\",\"kind\":\"lord\"}\n",
        ),
    ),
    (
        "authored/households.jsonl",
        concat!(
            "{\"id\":\"monks\",\"status\":\"canon\",\"kind\":\"religious-house\",\"keeper\":\"abbey\",\"size\":2}\n",
            "{\"id\":\"smiths\",\"status\":\"canon\",\"family_of\":\"lord\",\"class\":\"labourer\",\"size\":2}\n",
        ),
    ),
    (
        "authored/persons.jsonl",
        concat!(
            "{\"id\":\"ann\",\"status\":\"canon\",\"household\":\"smiths\",\"head\":true,\"sex\":\"female\",\"statuses\":[{\"dimension\":\"freedom\",\"status\":\"free\"},{\"dimension\":\"estate\",\"status\":\"commoner\"}]}\n",
            "{\"id\":\"bob\",\"status\":\"canon\",\"household\":\"smiths\",\"sex\":\"male\"}\n",
        ),
    ),
    (
        "authored/names.jsonl",
        concat!(
            "{\"id\":\"lane-name\",\"status\":\"canon\",\"name\":\"Lane\",\"of\":[\"lane\",\"stub\"]}\n",
            "{\"id\":\"ward-name\",\"status\":\"canon\",\"name\":\"The Ward\",\"of\":[\"ward\"]}\n",
        ),
    ),
    (
        "generated/water.jsonl",
        "{\"id\":\"river-g1-0\",\"status\":\"generated\",\"kind\":\"river\",\"at\":[3,3]}\n",
    ),
    (
        "authored/parcels.jsonl",
        concat!(
            "{\"id\":\"corner\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[70,0],[90,0],[90,20],[70,20]]}\n",
            "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[50,0],[70,0],[70,20]]}\n",
            "{\"id\":\"strip\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[50,0],[70,20],[90,90]]}\n",
        ),
    ),
    (
        "authored/structures.jsonl",
        "{\"id\":\"house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":600,\"footprint\":[[50,0],[70,0],[70,20]]}\n",
    ),
    (
        "authored/holdings.jsonl",
        concat!(
            "{\"id\":\"floor-let\",\"status\":\"canon\",\"dwelling\":\"house-floor\",\"tenure\":\"at-will\",\"held_of\":\"plot-freehold\",\"holder\":\"smiths\"}\n",
            "{\"id\":\"plot-freehold\",\"status\":\"canon\",\"parcel\":\"plot\",\"tenure\":\"freehold\",\"holder\":\"lord\"}\n",
            "{\"id\":\"vale-demesne\",\"status\":\"canon\",\"rural_unit\":\"vale\",\"tenure\":\"frankalmoign\",\"holder\":\"abbey\"}\n",
            "{\"id\":\"vale-fields\",\"status\":\"canon\",\"rural_unit\":\"vale\",\"land\":\"arable\",\"area\":800,\"number\":4,\"tenure\":\"villeinage\",\"held_of\":\"vale-demesne\",\"owner_kind\":\"customary-tenant\",\"class\":\"smallholder\"}\n",
        ),
    ),
    (
        "authored/establishments.jsonl",
        "{\"id\":\"forge\",\"status\":\"canon\",\"kind\":\"smithy\",\"structure\":\"house\",\"operator\":\"smiths\"}\n",
    ),
    (
        "authored/finishes.jsonl",
        "{\"id\":\"finish-white\",\"status\":\"canon\",\"finish\":\"white\",\"factor\":40}\n",
    ),
];

/// The city of [`UPPER`].
fn upper() -> Layers {
    with_files(&UPPER)
}

/// The frame of an authored, canon feature.
fn canon() -> Frame {
    Frame {
        status: Status::Canon,
        external: None,
    }
}

/// The findings of tiers 1 and 2.
fn validate(layers: &Layers, ruleset: Option<&Ruleset>) -> Vec<Finding> {
    exact(layers, ruleset).findings()
}

/// The findings of tiers 1 and 2, without a ruleset.
fn findings(layers: &Layers) -> Vec<Finding> {
    validate(layers, None)
}

/// The single finding of a city, without a ruleset.
fn only(layers: &Layers) -> Finding {
    let found = findings(layers);
    assert_eq!(found.len(), 1, "{found:#?}");
    found.into_iter().next().unwrap()
}

#[test]
fn a_city_using_every_layer_has_no_topological_findings() {
    let layers = upper();
    assert_eq!(findings(&layers), Vec::new());
    assert_eq!(validate(&layers, Some(&fixture_ruleset())), Vec::new());
}

#[test]
fn a_tract_rechecks_its_works_when_the_feature_or_the_ruleset_changes() {
    let mut layers = upper();
    let track = layers.region.route_legs.handle("track").unwrap();
    layers
        .region
        .tracts
        .insert(
            id("lowland"),
            (
                canon(),
                TractRow {
                    rural_units: vec![layers.region.rural_units.handle("vale").unwrap()],
                    districts: vec![],
                    parcels: vec![],
                    route_legs: vec![track],
                    protected_by: vec![TractWork::RouteLeg(track)],
                    flooded_by: vec![TractWork::RouteLeg(track)],
                },
            ),
        )
        .unwrap();
    let ruleset = fixture_ruleset();
    let mut validation = exact(&layers, None);
    assert!(validation.findings().is_empty());

    revalidate_with(
        &mut validation,
        &layers,
        Some(&ruleset),
        &Change {
            ruleset: true,
            ..Change::default()
        },
    );
    assert_eq!(
        summary(&validation.findings()),
        [
            (TRACT_WORK_WITHOUT_PROTECTION, vec!["lowland", "track"]),
            (TRACT_WORK_WITHOUT_FLOODING, vec!["lowland", "track"]),
        ]
    );

    edit(&mut layers.region.route_legs, "track", |_, row| {
        row.works.push(id("causeway"));
    });
    revalidate(&mut validation, &layers, Some(&ruleset), &["track"]);
    assert!(validation.findings().is_empty());

    let lane = layers.physical.streets.segments.handle("lane").unwrap();
    edit(&mut layers.physical.streets.segments, "lane", |_, row| {
        row.works.push(id("bridge"));
    });
    edit(&mut layers.region.tracts, "lowland", |_, row| {
        row.protected_by.push(TractWork::StreetSegment(lane));
    });
    revalidate(
        &mut validation,
        &layers,
        Some(&ruleset),
        &["lane", "lowland"],
    );
    let found = validation.findings();
    assert_eq!(
        summary(&found),
        [(TRACT_WORK_WITHOUT_PROTECTION, vec!["lowland", "lane"])]
    );
    assert_eq!(found[0].numbers, BTreeMap::from([("index", 1)]));

    edit(&mut layers.region.tracts, "lowland", |_, row| {
        row.rural_units.clear();
        row.route_legs.push(track);
    });
    assert_eq!(
        summary(&findings(&layers)),
        [
            (TRACT_WITHOUT_MEMBERS, vec!["lowland"]),
            (TRACT_REFERENCE_TWICE, vec!["lowland"]),
        ]
    );

    layers.region.route_legs.remove_id("track").unwrap();
    let dangling = findings(&layers)
        .into_iter()
        .filter(|finding| finding.code == DANGLING_REFERENCE && finding.features == [id("lowland")])
        .count();
    assert_eq!(dangling, 4);
}

#[test]
fn a_tract_rechecks_district_and_parcel_references_after_edits() {
    let mut layers = upper();
    let ward = layers.physical.districts.handle("ward").unwrap();
    let plot = layers.physical.cadastre.parcels.handle("plot").unwrap();
    let tracts = &mut layers.region.tracts;
    tracts
        .insert(
            id("lowland"),
            (
                canon(),
                TractRow {
                    rural_units: vec![],
                    districts: vec![ward],
                    parcels: vec![plot, plot],
                    route_legs: vec![],
                    protected_by: vec![],
                    flooded_by: vec![],
                },
            ),
        )
        .unwrap();
    assert_eq!(only(&layers).code, TRACT_REFERENCE_TWICE);

    let mut validation = exact(&layers, None);
    edit(&mut layers.region.tracts, "lowland", |_, row| {
        row.districts.push(ward);
        row.parcels.pop();
    });
    revalidate(&mut validation, &layers, None, &["lowland"]);
    assert!(only(&layers).message.contains("`districts`"));

    edit(&mut layers.region.tracts, "lowland", |_, row| {
        row.districts.pop();
    });
    revalidate(&mut validation, &layers, None, &["lowland"]);
    assert!(validation.findings().is_empty());

    layers.physical.districts.remove_id("ward").unwrap();
    layers.physical.cadastre.parcels.remove_id("plot").unwrap();
    revalidate(&mut validation, &layers, None, &["ward", "plot"]);
    let dangling: Vec<_> = validation
        .findings()
        .into_iter()
        .filter(|finding| finding.features == [id("lowland")])
        .collect();
    assert_eq!(dangling.len(), 2);
    for (finding, field) in dangling.iter().zip(["districts", "parcels"]) {
        assert_eq!(finding.code, DANGLING_REFERENCE);
        assert!(finding.message.contains(field));
        assert_eq!(finding.numbers, BTreeMap::from([("index", 0)]));
    }
}

#[test]
fn attached_work_kinds_must_be_distinct_declared_and_of_the_feature_form() {
    let mut layers = upper();
    let kinds = || vec![id("house"), id("undeclared"), id("house")];
    edit(&mut layers.region.route_legs, "track", |_, row| {
        row.works = kinds()
    });
    edit(&mut layers.physical.streets.segments, "lane", |_, row| {
        row.works = kinds()
    });
    edit(&mut layers.physical.water, "brook", |_, row| {
        row.works = kinds()
    });

    let duplicates = exact(&layers, None).findings();
    assert_eq!(duplicates.len(), 3);
    let checked = exact(&layers, Some(&fixture_ruleset())).findings();
    assert_eq!(checked.len(), 12);
    for feature in ["track", "lane", "brook"] {
        let duplicate = duplicates
            .iter()
            .find(|f| f.features == [id(feature)])
            .unwrap();
        assert_eq!(duplicate.code, WORK_KIND_TWICE);
        assert_eq!(
            duplicate.numbers,
            BTreeMap::from([("first", 0), ("second", 2)])
        );
        let keys: Vec<_> = checked
            .iter()
            .filter(|f| f.features == [id(feature)] && f.code != WORK_KIND_TWICE)
            .map(|f| (f.code, f.numbers["index"]))
            .collect();
        assert_eq!(
            keys,
            [
                (UNKNOWN_RULESET_KEY, 1),
                (KIND_OF_WORK_MISPLACED, 0),
                (KIND_OF_WORK_MISPLACED, 2),
            ]
        );
    }

    edit(&mut layers.region.route_legs, "track", |_, row| {
        row.works = vec![id("causeway")]
    });
    edit(&mut layers.physical.streets.segments, "lane", |_, row| {
        row.works = vec![id("bridge"), id("paving")]
    });
    edit(&mut layers.physical.water, "brook", |_, row| {
        row.works = vec![id("well")]
    });
    assert!(
        exact(&layers, Some(&fixture_ruleset()))
            .findings()
            .is_empty()
    );
}

#[test]
fn a_reference_to_a_removed_feature_is_reported_by_the_feature_that_makes_it() {
    let mut layers = upper();
    layers.actors.households.remove_id("smiths").unwrap();
    let finding = &findings(&layers)[0];
    assert_eq!(finding.severity, Severity::Error);
    assert_eq!(finding.code, DANGLING_REFERENCE);
    assert_eq!(finding.features, vec![id("ann")]);
    assert!(finding.numbers.is_empty());
    assert_eq!(
        finding.message,
        "The person `ann` names in `household` a household that is no longer in the place. Name \
         one that is, or remove the reference."
    );

    // A reference in a list gives its index.
    let mut layers = upper();
    layers.region.rural_units.remove_id("vale").unwrap();
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (DANGLING_REFERENCE, vec!["vale-road"]),
            (DANGLING_REFERENCE, vec!["leat"]),
            (DANGLING_REFERENCE, vec!["abbey"]),
            (DANGLING_REFERENCE, vec!["vale-demesne"]),
            (DANGLING_REFERENCE, vec!["vale-fields"]),
        ]
    );
    assert_eq!(found[1].numbers, BTreeMap::from([("index", 0)]));
    assert!(
        found[1]
            .message
            .contains("names in `waters`, at index 0, a rural unit")
    );
    assert_eq!(found[2].numbers, BTreeMap::from([("index", 1)]));
    assert!(
        found[2]
            .message
            .contains("in `jurisdiction`, at index 1, a rural unit")
    );
}

#[test]
fn every_kind_of_reference_is_checked() {
    let mut layers = upper();
    let physical = &mut layers.physical;
    for (table, ids) in [
        (
            &mut physical.streets.nodes as &mut dyn RemoveId,
            &["a", "b"][..],
        ),
        (&mut physical.fortifications, &["wall"]),
        (&mut physical.water, &["brook", "pond"]),
        (&mut physical.structures, &["house"]),
    ] {
        for id in ids {
            table.remove_id(id);
        }
    }
    layers.physical.districts.remove_id("town").unwrap();
    layers.region.channels.remove_id("spring").unwrap();
    layers.region.route_legs.remove_id("track").unwrap();
    layers.region.gateways.remove_id("landing").unwrap();
    layers.actors.actors.remove_id("lord").unwrap();
    layers.actors.actors.remove_id("abbey").unwrap();
    layers.physical.cadastre.parcels.remove_id("plot").unwrap();
    layers
        .physical
        .cadastre
        .city_blocks
        .remove_id("block")
        .unwrap();
    layers.physical.streets.segments.remove_id("stub").unwrap();
    // The lane's segment is gone from the house's entrance too, so put an entrance on it.
    let lane = layers.physical.streets.segments.handle("lane").unwrap();
    edit(&mut layers.physical.structures, "block-g1-1", |_, row| {
        row.entrances = vec![Position {
            along: lane,
            side: Side::Left,
            offset: 0,
        }];
    });
    layers.physical.streets.segments.remove_id("lane").unwrap();
    let found = findings(&layers);
    let dangling: Vec<(&str, String)> = found
        .iter()
        .filter(|f| f.code == DANGLING_REFERENCE)
        .map(|f| {
            let field = f.message.split('`').nth(3).unwrap().to_owned();
            (f.features[0].as_str(), field)
        })
        .collect();
    let expected = [
        ("ward", "within"),
        ("gate", "on"),
        ("block-g1-0", "city_block"),
        ("corner", "city_block"),
        ("strip", "city_block"),
        ("block-g1-1", "entrances"),
        ("vale-road", "gateway"),
        ("vale-road", "legs"),
        ("leat", "fed_by"),
        ("leat", "fed_by_water"),
        ("leat", "feeds"),
        ("house-floor", "structure"),
        ("monks", "keeper"),
        ("smiths", "family_of"),
        ("plot-freehold", "parcel"),
        ("plot-freehold", "holder"),
        ("vale-demesne", "holder"),
        ("forge", "structure"),
        ("lane-name", "of"),
        ("lane-name", "of"),
    ];
    let expected: Vec<(&str, String)> = expected
        .iter()
        .map(|(feature, field)| (*feature, (*field).to_owned()))
        .collect();
    assert_eq!(dangling, expected);

    // A gate, a segment's nodes, a frontage and a gateway's node.
    let mut layers = with_files(&[
        UPPER[0],
        UPPER[1],
        (
            "authored/street-nodes.jsonl",
            concat!(
                "{\"id\":\"a\",\"status\":\"canon\",\"gate\":\"gate\",\"at\":[40,0]}\n",
                "{\"id\":\"b\",\"status\":\"canon\",\"at\":[40,100]}\n",
            ),
        ),
        (
            "authored/parcels.jsonl",
            concat!(
                "{\"id\":\"corner\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[70,0],[90,0],[90,20],[70,20]]}\n",
                "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"frontage\":[{\"along\":\"stub\",\"side\":\"left\",\"from\":0,\"to\":10}],\"ring\":[[50,0],[70,0],[70,20]]}\n",
                "{\"id\":\"strip\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[50,0],[70,20],[90,90]]}\n",
            ),
        ),
        UPPER[3],
    ]);
    layers.physical.fortifications.remove_id("gate").unwrap();
    layers.physical.streets.segments.remove_id("stub").unwrap();
    assert_eq!(
        summary(&findings(&layers)),
        [
            (DANGLING_REFERENCE, vec!["a"]),
            (DANGLING_REFERENCE, vec!["plot"]),
        ]
    );
    layers.physical.streets.nodes.remove_id("a").unwrap();
    assert_eq!(
        summary(&findings(&layers)),
        [
            (DANGLING_REFERENCE, vec!["lane"]),
            (DANGLING_REFERENCE, vec!["plot"]),
            (DANGLING_REFERENCE, vec!["landing"]),
        ]
    );
}

/// A table whose features can be removed by identifier, so that tables of several layers can be
/// listed together.
trait RemoveId {
    fn remove_id(&mut self, id: &str);
}

impl<L, C: Columns + Clone> RemoveId for FeatureTable<L, C> {
    fn remove_id(&mut self, id: &str) {
        FeatureTable::remove_id(self, id).unwrap();
    }
}

#[test]
fn an_identifier_given_to_two_layers_is_reported_by_each() {
    let mut layers = upper();
    let row = crate::layers::districts::DistrictRow {
        within: None,
        ring: vec![
            crate::geom::Point::new(0, 0),
            crate::geom::Point::new(5, 0),
            crate::geom::Point::new(5, 5),
        ],
    };
    layers
        .physical
        .districts
        .insert(id("house"), (canon(), row))
        .unwrap();
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (DUPLICATE_IDENTIFIER, vec!["house"]),
            (DUPLICATE_IDENTIFIER, vec!["house"]),
        ]
    );
    assert_eq!(
        found[0].message,
        "The district `house` has the identifier of the structure `house`, and an identifier is \
         unique across the document. Give one of them another identifier."
    );
    assert!(
        found[1]
            .message
            .starts_with("The structure `house` has the identifier of the district")
    );
}

#[test]
fn a_feature_that_names_itself_is_a_cycle_of_one() {
    let mut layers = upper();
    let ward = layers.physical.districts.handle("ward").unwrap();
    edit(&mut layers.physical.districts, "ward", |_, row| {
        row.within = Some(ward);
    });
    let finding = only(&layers);
    assert_eq!(finding.code, REFERENCE_CYCLE);
    assert_eq!(finding.features, vec![id("ward")]);
    assert_eq!(finding.numbers, BTreeMap::from([("length", 1)]));
    assert_eq!(
        finding.message,
        "The district `ward` names itself in `within`. Remove the reference."
    );
}

#[test]
fn every_feature_on_a_cycle_reports_it_and_one_leading_into_it_does_not() {
    let mut layers = upper();
    let districts = &mut layers.physical.districts;
    let (town, ward) = (
        districts.handle("town").unwrap(),
        districts.handle("ward").unwrap(),
    );
    edit(districts, "town", |_, row| row.within = Some(ward));
    edit(districts, "far", |_, row| row.within = Some(town));
    // The rings do not lie within one another either, which geometry reports.
    let found: Vec<Finding> = findings(&layers)
        .into_iter()
        .filter(|f| f.code != crate::validate::geometry::DISTRICT_NOT_WITHIN)
        .collect();
    assert_eq!(
        summary(&found),
        [
            (REFERENCE_CYCLE, vec!["town", "ward"]),
            (REFERENCE_CYCLE, vec!["ward", "town"]),
        ]
    );
    assert_eq!(
        found[0].message,
        "The district `town` leads back to itself through `within`, by way of `ward`. Remove one \
         of the references so that the chain ends."
    );
    assert_eq!(found[0].numbers, BTreeMap::from([("length", 2)]));
}

#[test]
fn cycles_of_water_fortifications_channels_and_actors_are_reported() {
    let mut layers = upper();
    let physical = &mut layers.physical;
    let (brook, well) = (
        physical.water.handle("brook").unwrap(),
        physical.water.handle("well").unwrap(),
    );
    // The pond is fed by the brook and the well, and the well by the pond: the brook leads into
    // the cycle but is not on it.
    let pond = physical.water.handle("pond").unwrap();
    edit(&mut physical.water, "pond", |_, row| {
        row.fed_by = vec![brook, well]
    });
    edit(&mut physical.water, "well", |_, row| {
        row.fed_by = vec![pond]
    });
    // The wall is placed on the gate, which is placed on the wall.
    let gate = physical.fortifications.handle("gate").unwrap();
    edit(&mut physical.fortifications, "wall", |_, row| {
        row.shape = FortificationShape::On(Position {
            along: gate,
            side: Side::Centre,
            offset: 0,
        });
    });
    // The spring is fed by the leat, which it feeds.
    let leat = layers.region.channels.handle("leat").unwrap();
    edit(&mut layers.region.channels, "spring", |_, row| {
        row.fed_by = vec![leat]
    });
    // The lord answers to the abbey, which answers to the lord.
    let abbey = layers.actors.actors.handle("abbey").unwrap();
    edit(&mut layers.actors.actors, "lord", |_, row| {
        row.overlord = Some(abbey)
    });
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (REFERENCE_CYCLE, vec!["pond", "well"]),
            (REFERENCE_CYCLE, vec!["well", "pond"]),
            (REFERENCE_CYCLE, vec!["gate", "wall"]),
            (POSITION_NOT_ON_LINE, vec!["gate", "wall"]),
            (REFERENCE_CYCLE, vec!["wall", "gate"]),
            (POSITION_NOT_ON_LINE, vec!["wall", "gate"]),
            (REFERENCE_CYCLE, vec!["leat", "spring"]),
            (REFERENCE_CYCLE, vec!["spring", "leat"]),
            (REFERENCE_CYCLE, vec!["abbey", "lord"]),
            (REFERENCE_CYCLE, vec!["lord", "abbey"]),
        ]
    );
    assert!(found[0].message.contains("through `fed_by`"));
    assert!(found[2].message.contains("through `on`"));
    assert!(found[8].message.contains("through `overlord`"));
}

#[test]
fn a_longer_cycle_names_its_features_in_order() {
    let mut layers = upper();
    let water = &mut layers.physical.water;
    let (brook, pond, well) = (
        water.handle("brook").unwrap(),
        water.handle("pond").unwrap(),
        water.handle("well").unwrap(),
    );
    edit(water, "brook", |_, row| row.fed_by = vec![pond]);
    edit(water, "pond", |_, row| row.fed_by = vec![well]);
    edit(water, "well", |_, row| row.fed_by = vec![brook]);
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (REFERENCE_CYCLE, vec!["brook", "pond", "well"]),
            (REFERENCE_CYCLE, vec!["pond", "well", "brook"]),
            (REFERENCE_CYCLE, vec!["well", "brook", "pond"]),
        ]
    );
    assert!(found[0].message.contains("by way of `pond`, `well`."));
}

#[test]
fn ruleset_keys_are_resolved_against_the_ruleset() {
    let mut layers = upper();
    edit(&mut layers.physical.streets.segments, "stub", |_, row| {
        row.kind = id("tramway");
    });
    edit(&mut layers.region.rural_units, "vale", |_, row| {
        row.land[1].kind = id("fen");
    });
    edit(&mut layers.region.route_legs, "track", |_, row| {
        row.kind = id("viaduct");
    });
    edit(&mut layers.region.gateways, "landing", |_, row| {
        row.kind = id("postern");
    });
    edit(&mut layers.dwellings, "house-floor", |_, row| {
        row.share = id("loft")
    });
    edit(&mut layers.actors.actors, "abbey", |_, row| {
        row.kind = id("priory");
    });
    edit(&mut layers.actors.households, "smiths", |_, row| {
        row.class = Some(id("merchant"));
    });
    edit(&mut layers.actors.households, "monks", |_, row| {
        row.kind = Some(id("leper-house"));
    });
    edit(&mut layers.establishments, "forge", |_, row| {
        row.kind = id("tannery");
    });
    edit(&mut layers.actors.persons, "bob", |_, row| {
        row.occupation = Some(id("alchemist"));
    });
    edit(&mut layers.actors.persons, "ann", |_, row| {
        row.occupation = Some(id("smith"));
        row.statuses = vec![
            PersonStatus {
                dimension: id("citizenship"),
                status: id("burgess"),
            },
            PersonStatus {
                dimension: id("freedom"),
                status: id("thrall"),
            },
            PersonStatus {
                dimension: id("estate"),
                status: id("serf"),
            },
        ];
    });
    // Without a ruleset, nothing is found, but the checks read for one.
    assert_eq!(findings(&layers), Vec::new());
    assert!(Validation::new(&layers, None).reads_ruleset());

    let found = validate(&layers, Some(&fixture_ruleset()));
    assert_eq!(
        summary(&found),
        [
            (UNKNOWN_RULESET_KEY, vec!["stub"]),
            (UNKNOWN_RULESET_KEY, vec!["vale"]),
            (UNKNOWN_RULESET_KEY, vec!["landing"]),
            (UNKNOWN_RULESET_KEY, vec!["track"]),
            (UNKNOWN_RULESET_KEY, vec!["house-floor"]),
            (UNKNOWN_RULESET_KEY, vec!["abbey"]),
            (UNKNOWN_RULESET_KEY, vec!["monks"]),
            (UNKNOWN_RULESET_KEY, vec!["smiths"]),
            (UNKNOWN_RULESET_KEY, vec!["ann"]),
            (UNKNOWN_RULESET_KEY, vec!["ann"]),
            (STATUS_NOT_IN_DIMENSION, vec!["ann"]),
            (UNKNOWN_RULESET_KEY, vec!["bob"]),
            (UNKNOWN_RULESET_KEY, vec!["forge"]),
        ]
    );
    assert_eq!(
        found[0].message,
        "The street segment `stub` gives `tramway` in `kind`, which the ruleset does not declare \
         among its kinds of leg in markets.json. Use a declared key, or declare it."
    );
    assert_eq!(
        found[1].message,
        "The rural unit `vale` gives `fen` in `land`, which the ruleset does not declare among \
         its kinds of land in production.json. Use a declared key, or declare it."
    );
    assert_eq!(found[1].numbers, BTreeMap::from([("index", 1)]));
    assert_eq!(
        found[2].message,
        "The gateway `landing` gives `postern` in `kind`, which the ruleset does not declare \
         among its kinds of gateway in markets.json. Use a declared key, or declare it."
    );
    assert_eq!(
        found[3].message,
        "The route leg `track` gives `viaduct` in `kind`, which the ruleset does not declare \
         among its kinds of leg in markets.json. Use a declared key, or declare it."
    );
    let found = &found[4..];
    assert_eq!(
        found[0].message,
        "The dwelling `house-floor` gives `loft` in `share`, which the ruleset does not declare \
         among its dwelling shares in society.json. Use a declared key, or declare it."
    );
    assert_eq!(
        found[1].message,
        "The actor `abbey` gives `priory` in `kind`, which the ruleset does not declare among \
         its kinds of actor in actors.json. Use a declared key, or declare it."
    );
    let found = &found[1..];
    assert_eq!(
        found[1].message,
        "The household `monks` gives `leper-house` in `kind`, which the ruleset does not declare \
         among its kinds of institutional household in work.json. Use a declared key, or \
         declare it."
    );
    let found = &found[1..];
    assert!(found[1].message.contains("`merchant` in `class`"));
    assert!(found[2].message.contains("among its dimensions of status"));
    assert_eq!(found[2].numbers, BTreeMap::from([("index", 0)]));
    assert!(found[3].message.contains("`thrall` in `statuses`"));
    assert_eq!(found[3].numbers, BTreeMap::from([("index", 1)]));
    assert_eq!(
        found[4].message,
        "The person `ann` gives the status `serf` in the dimension `estate` in `statuses`, but it \
         is a status of the dimension `freedom`. Give it with its own dimension, or give a status \
         of `estate`."
    );
    assert_eq!(found[4].numbers, BTreeMap::from([("index", 2)]));
    assert_eq!(
        found[5].message,
        "The person `bob` gives `alchemist` in `occupation`, which the ruleset does not declare \
         among its occupations in work.json. Use a declared key, or declare it."
    );
    assert_eq!(
        found[6].message,
        "The establishment `forge` gives `tannery` in `kind`, which the ruleset does not declare \
         among its kinds of establishment in work.json. Use a declared key, or declare it."
    );
}

#[test]
fn the_people_of_a_rural_unit_are_under_a_bond_or_of_a_status_and_the_bound_have_a_master() {
    let people = |standing, number| RuralPeople {
        standing,
        number: NonZeroU32::new(number).unwrap(),
    };
    let bond = |bond| RuralStanding::Bond(id(bond));
    let status = |status| RuralStanding::Status(id(status));
    let ruleset = fixture_ruleset();
    let mut layers = upper();
    edit(&mut layers.region.rural_units, "vale", |_, row| {
        row.people = vec![people(bond("slavery"), 20), people(status("serf"), 30)];
    });
    let mut validation = exact(&layers, Some(&ruleset));
    assert_eq!(validation.findings(), Vec::new());

    edit(&mut layers.region.rural_units, "vale", |_, row| {
        row.people = vec![
            people(bond("peonage"), 1),
            people(status("slave"), 2),
            people(status("thrall"), 3),
            people(status("thrall"), 4),
        ];
    });
    revalidate(&mut validation, &layers, Some(&ruleset), &["vale"]);
    let found = validation.findings();
    let mut codes: Vec<_> = found.iter().map(|finding| finding.code).collect();
    codes.sort_unstable();
    assert_eq!(
        codes,
        [
            PEOPLE_GIVEN_TWICE,
            PEOPLE_STATUS_BONDABLE,
            UNKNOWN_RULESET_KEY,
            UNKNOWN_RULESET_KEY,
            UNKNOWN_RULESET_KEY,
        ]
    );
    let of = |code| found.iter().find(|finding| finding.code == code).unwrap();
    assert_eq!(
        of(PEOPLE_GIVEN_TWICE).message,
        "The rural unit `vale` gives the status `thrall` twice in `people`, at 2 and 3. Give each \
         bond and status once, with all its people."
    );
    assert_eq!(
        of(PEOPLE_STATUS_BONDABLE).message,
        "The rural unit `vale` gives people of the status `slave` in `people`, which is held only \
         under a bond. Give their `bond` in place of the status."
    );
    assert_eq!(
        of(PEOPLE_STATUS_BONDABLE).numbers,
        BTreeMap::from([("index", 1)])
    );
    assert_eq!(
        of(UNKNOWN_RULESET_KEY).message,
        "The rural unit `vale` gives `peonage` in `people`, which the ruleset does not declare \
         among its bonds in society.json. Use a declared key, or declare it."
    );

    // A holding of land in the unit is enough for its people to have a master.
    edit(&mut layers.region.rural_units, "vale", |_, row| {
        row.people = vec![people(bond("slavery"), 20)];
    });
    edit(&mut layers.holdings, "vale-fields", |_, row| {
        row.held_of = None;
    });
    layers.holdings.remove_id("vale-demesne").unwrap();
    let edited = ["vale", "vale-demesne", "vale-fields"];
    revalidate(&mut validation, &layers, Some(&ruleset), &edited);
    assert_eq!(validation.findings(), Vec::new());
    layers.holdings.remove_id("vale-fields").unwrap();
    revalidate(&mut validation, &layers, Some(&ruleset), &["vale-fields"]);
    assert_eq!(
        summary(&validation.findings()),
        [(BOUND_PEOPLE_WITHOUT_MASTER, vec!["vale"])]
    );
    // People of a status have no master.
    edit(&mut layers.region.rural_units, "vale", |_, row| {
        row.people = vec![people(status("serf"), 20)];
    });
    revalidate(&mut validation, &layers, Some(&ruleset), &["vale"]);
    assert_eq!(validation.findings(), Vec::new());
}

#[test]
fn tenures_and_kinds_of_owner_are_resolved_against_holdings() {
    let mut layers = upper();
    edit(&mut layers.holdings, "plot-freehold", |_, row| {
        row.tenure = id("allod");
    });
    edit(&mut layers.holdings, "vale-fields", |_, row| {
        let Holder::Open(open) = &mut row.holder else {
            panic!("the fields are held open");
        };
        open.owner_kind = id("squatter");
    });
    edit(&mut layers.establishments, "forge", |_, row| {
        row.operator = Operator::Open(OpenOperator {
            tenure: id("copyhold"),
            owner_kind: id("absentee"),
        });
    });
    let found = validate(&layers, Some(&fixture_ruleset()));
    assert_eq!(
        summary(&found),
        [
            (UNKNOWN_RULESET_KEY, vec!["plot-freehold"]),
            (UNKNOWN_RULESET_KEY, vec!["vale-fields"]),
            (UNKNOWN_RULESET_KEY, vec!["forge"]),
            (UNKNOWN_RULESET_KEY, vec!["forge"]),
        ]
    );
    assert_eq!(
        found[0].message,
        "The holding `plot-freehold` gives `allod` in `tenure`, which the ruleset does not \
         declare among its tenures in holdings.json. Use a declared key, or declare it."
    );
    assert_eq!(
        found[1].message,
        "The holding `vale-fields` gives `squatter` in `owner_kind`, which the ruleset does not \
         declare among its kinds of owner in holdings.json. Use a declared key, or declare it."
    );
    assert!(found[2].message.contains("`copyhold` in `tenure`"));
    assert!(found[3].message.contains("`absentee` in `owner_kind`"));
}

#[test]
fn kinds_of_leg_do_not_resolve_against_a_ruleset_that_declares_none() {
    let mut ruleset = fixture_ruleset();
    ruleset.mechanisms.markets.legs = None;
    let found = validate(&upper(), Some(&ruleset));
    assert_eq!(
        summary(&found),
        [
            (UNKNOWN_RULESET_KEY, vec!["lane"]),
            (UNKNOWN_RULESET_KEY, vec!["stub"]),
            (UNKNOWN_RULESET_KEY, vec!["track"]),
        ]
    );
}

#[test]
fn only_features_with_ruleset_keys_to_resolve_read_the_ruleset() {
    // Every street segment, fortification, structure and feature of water has a kind to
    // resolve, so the city has none. A rural unit without land, a household without a class or a
    // kind, and a person without statuses, have no key to resolve, and a rural unit without
    // households has none to compare with the priors.
    assert!(Validation::new(&with_files(&VALID), None).reads_ruleset());
    assert!(!Validation::new(&with_files(&NO_KEYS), None).reads_ruleset());
    for (file, _) in NO_KEYS {
        let others: Vec<_> = NO_KEYS.into_iter().filter(|(f, _)| *f != file).collect();
        assert!(Validation::new(&with_files(&others), None).reads_ruleset());
    }
    let files = [
        NO_KEYS[0],
        NO_KEYS[1],
        NO_KEYS[2],
        NO_KEYS[3],
        NO_KEYS[4],
        (
            "authored/rural-units.jsonl",
            "{\"id\":\"vale\",\"status\":\"canon\",\"households\":0}\n",
        ),
        (
            "authored/tracts.jsonl",
            "{\"id\":\"lowland\",\"status\":\"canon\",\"rural_units\":[\"vale\"]}\n",
        ),
        (
            "authored/households.jsonl",
            "{\"id\":\"smiths\",\"status\":\"canon\"}\n",
        ),
        (
            "authored/persons.jsonl",
            "{\"id\":\"ann\",\"status\":\"canon\",\"household\":\"smiths\",\"sex\":\"female\"}\n",
        ),
    ];
    assert!(!Validation::new(&with_files(&files), None).reads_ruleset());
    // A person with an occupation has a key to resolve, and so does every establishment.
    let mut layers = with_files(&files);
    edit(&mut layers.actors.persons, "ann", |_, row| {
        row.occupation = Some(id("smith"));
    });
    assert!(Validation::new(&layers, None).reads_ruleset());
    // So does an institutional household, by its kind.
    let mut layers = with_files(&files);
    edit(&mut layers.actors.households, "smiths", |_, row| {
        row.kind = Some(id("religious-house"));
    });
    assert!(Validation::new(&layers, None).reads_ruleset());
    let with_establishment = [
        NO_KEYS[0],
        NO_KEYS[1],
        NO_KEYS[2],
        NO_KEYS[3],
        NO_KEYS[4],
        (
            "authored/establishments.jsonl",
            "{\"id\":\"stall\",\"status\":\"canon\",\"kind\":\"market\",\"parcel\":\"plot\",\"tenure\":\"at-will\",\"owner_kind\":\"owner-occupied\"}\n",
        ),
    ];
    assert!(Validation::new(&with_files(&with_establishment), None).reads_ruleset());
    // Every actor has a kind to resolve.
    let with_actor = [
        NO_KEYS[0],
        NO_KEYS[1],
        NO_KEYS[2],
        NO_KEYS[3],
        NO_KEYS[4],
        (
            "authored/actors.jsonl",
            "{\"id\":\"lord\",\"status\":\"canon\",\"kind\":\"lord\"}\n",
        ),
    ];
    assert!(Validation::new(&with_files(&with_actor), None).reads_ruleset());
    let mut with_channel = NO_KEYS.to_vec();
    with_channel.push((
        "authored/channels.jsonl",
        "{\"id\":\"cut\",\"status\":\"canon\",\"kind\":\"canal\"}\n",
    ));
    assert!(Validation::new(&with_files(&with_channel), None).reads_ruleset());
}

#[test]
fn an_empty_external_reference_is_reported() {
    let mut layers = upper();
    edit(
        &mut layers.physical.terrain.spot_heights,
        "spot",
        |frame, _| {
            frame.external = Some(String::new());
        },
    );
    let finding = only(&layers);
    assert_eq!(finding.code, EXTERNAL_EMPTY);
    assert_eq!(
        finding.message,
        "The spot height `spot` has an empty `external`. Give the reference, or remove the field."
    );
}

#[test]
fn generated_features_must_come_from_a_generation_of_their_city_block() {
    // A generated feature without the generated form.
    let mut layers = upper();
    edit(&mut layers.physical.cadastre.parcels, "plot", |frame, _| {
        frame.status = Status::Generated;
    });
    let finding = only(&layers);
    assert_eq!(finding.code, IDENTIFIER_NOT_GENERATED_FORM);
    assert_eq!(finding.features, vec![id("plot")]);

    // A city block whose generation goes back makes its generated features too late.
    let mut layers = upper();
    edit(
        &mut layers.physical.cadastre.city_blocks,
        "block",
        |_, row| {
            row.generation = 0;
        },
    );
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (GENERATION_NOT_REACHED, vec!["block-g1-0", "block"]),
            (GENERATION_NOT_REACHED, vec!["block-g1-1", "block"]),
            (GENERATION_NOT_REACHED, vec!["block-g1-2", "block"]),
            (GENERATION_NOT_REACHED, vec!["block-g1-3", "block"]),
        ]
    );
    assert_eq!(
        found[0].numbers,
        BTreeMap::from([("generation", 1), ("latest", 0)])
    );

    // A generated feature on the plane may have a scope that is not a city block, but one inside
    // city blocks may not.
    let mut layers = upper();
    let parcels = &mut layers.physical.cadastre.parcels;
    let handle = parcels.handle("block-g1-0").unwrap();
    let (frame, row) = parcels.get(handle).unwrap();
    parcels.insert(id("nowhere-g1-0"), (frame, row)).unwrap();
    // The copy also overlaps the parcel it copies.
    assert_eq!(
        summary(&findings(&layers)),
        [
            (PARCELS_OVERLAP, vec!["block", "block-g1-0", "nowhere-g1-0"]),
            (SCOPE_NOT_A_CITY_BLOCK, vec!["nowhere-g1-0"]),
        ]
    );
}

#[test]
fn a_generated_feature_must_lie_in_its_own_city_block() {
    let mut layers = upper();
    let blocks = &mut layers.physical.cadastre.city_blocks;
    let handle = blocks.handle("block").unwrap();
    let (frame, row) = blocks.get(handle).unwrap();
    let yard = blocks.insert(id("yard"), (frame, row)).unwrap();
    edit(
        &mut layers.physical.cadastre.parcels,
        "block-g1-0",
        |_, row| {
            row.city_block = yard;
        },
    );
    let found = findings(&layers);
    // The parcel lies in the yard, and so do the structure on it and the dwelling and the
    // establishment in that. The block has lost the parcel, and the yard has only that one.
    assert_eq!(
        summary(&found),
        [
            (BLOCK_NOT_TILED, vec!["block"]),
            (BLOCK_NOT_TILED, vec!["yard"]),
            (GENERATED_OUTSIDE_SCOPE, vec!["block-g1-0", "yard", "block"]),
            (GENERATED_OUTSIDE_SCOPE, vec!["block-g1-1", "yard", "block"]),
            (GENERATED_OUTSIDE_SCOPE, vec!["block-g1-2", "yard", "block"]),
            (GENERATED_OUTSIDE_SCOPE, vec!["block-g1-3", "yard", "block"]),
        ]
    );
    assert!(found[4].message.starts_with(
        "The dwelling `block-g1-2` was generated by the city block `block` but lies in `yard`"
    ));
    assert!(found[5].message.starts_with(
        "The establishment `block-g1-3` was generated by the city block `block` but lies in \
         `yard`"
    ));
}

#[test]
fn the_rules_of_the_region_and_of_actors_are_checked() {
    let mut layers = upper();
    edit(&mut layers.region.rural_units, "vale", |_, row| {
        row.land.push(LandArea {
            kind: id("arable"),
            area: 5,
        });
    });
    edit(&mut layers.region.routes, "vale-road", |_, row| {
        row.legs.clear()
    });
    edit(&mut layers.actors.actors, "abbey", |_, row| {
        let first = row.jurisdiction[0];
        row.jurisdiction.push(first);
    });
    edit(&mut layers.actors.actors, "lord", |_, row| {
        row.authorised = true
    });
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (LAND_KIND_TWICE, vec!["vale"]),
            (ROUTE_WITHOUT_LEGS, vec!["vale-road"]),
            (JURISDICTION_PLACE_TWICE, vec!["abbey"]),
            (AUTHORISED_WITHOUT_OVERLORD, vec!["lord"]),
        ]
    );
    assert_eq!(
        found[0].numbers,
        BTreeMap::from([("first", 0), ("second", 2)])
    );
    assert!(found[0].message.contains("the land `arable` twice"));
    assert_eq!(
        found[2].numbers,
        BTreeMap::from([("first", 0), ("second", 2)])
    );
    assert_eq!(
        found[3].message,
        "The actor `lord` is `authorised`, and it has no `overlord` to authorise it. Give it an \
         overlord, or remove `authorised`."
    );
}

#[test]
fn only_an_actor_of_a_kind_that_needs_authorisation_is_authorised() {
    let mut layers = upper();
    edit(&mut layers.actors.actors, "abbey", |_, row| {
        row.authorised = true
    });
    assert_eq!(findings(&layers), Vec::new());
    let found = validate(&layers, Some(&fixture_ruleset()));
    assert_eq!(summary(&found), [(AUTHORISATION_NOT_NEEDED, vec!["abbey"])]);
    assert_eq!(
        found[0].message,
        "The actor `abbey` is `authorised`, and its kind `abbey` needs no authorisation in \
         actors.json. Remove `authorised`, or give the kind an `authorisation`."
    );
    // The fixture's guilds need their overlord's authorisation.
    edit(&mut layers.actors.actors, "abbey", |_, row| {
        row.kind = id("guild")
    });
    assert_eq!(validate(&layers, Some(&fixture_ruleset())), Vec::new());
}

#[test]
fn a_household_has_the_fields_of_one_kind_of_household_and_a_size() {
    let mut layers = upper();
    let lord = layers.actors.actors.handle("lord").unwrap();
    edit(&mut layers.actors.households, "monks", |_, row| {
        row.class = Some(id("labourer"));
        row.family_of = Some(lord);
        row.size = Some(0);
    });
    edit(&mut layers.actors.households, "smiths", |_, row| {
        row.keeper = Some(lord);
    });
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (INSTITUTIONAL_HOUSEHOLD_WITH_CLASS, vec!["monks"]),
            (INSTITUTIONAL_HOUSEHOLD_WITH_FAMILY_OF, vec!["monks"]),
            (HOUSEHOLD_SIZE_ZERO, vec!["monks"]),
            (HOUSEHOLD_KEEPER_WITHOUT_KIND, vec!["smiths"]),
        ]
    );
}

#[test]
fn a_household_has_one_head_and_no_more_persons_than_its_size() {
    let mut layers = upper();
    edit(&mut layers.actors.persons, "bob", |_, row| row.head = true);
    let smiths = layers.actors.households.handle("smiths").unwrap();
    let cy = PersonRow {
        household: smiths,
        head: false,
        relation: None,
        sex: Sex::Male,
        born: None,
        statuses: Vec::new(),
        occupation: None,
    };
    layers
        .actors
        .persons
        .insert(id("cy"), (canon(), cy))
        .unwrap();
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (HOUSEHOLD_TWO_HEADS, vec!["smiths", "ann", "bob"]),
            (HOUSEHOLD_MORE_PERSONS_THAN_SIZE, vec!["smiths"]),
        ]
    );
    assert_eq!(found[0].numbers, BTreeMap::from([("heads", 2)]));
    assert_eq!(
        found[1].numbers,
        BTreeMap::from([("persons", 3), ("size", 2)])
    );
}

#[test]
fn the_members_of_a_household_have_relations_that_fit_its_head() {
    let mut layers = upper();
    edit(&mut layers.actors.households, "smiths", |_, row| {
        row.size = None
    });
    let bob = layers.actors.persons.handle("bob").unwrap();
    let (_, bob) = layers.actors.persons.get(bob).unwrap();
    for person in ["cy", "dee"] {
        let row = (canon(), bob.clone());
        layers.actors.persons.insert(id(person), row).unwrap();
    }
    let mut set = |person: &str, relation, born| {
        edit(&mut layers.actors.persons, person, |_, row| {
            row.relation = relation;
            row.born = born;
        });
        findings(&layers)
    };
    // Ann heads the smiths. A child may be born in any later year, or have no year.
    set("ann", None, Some(1300));
    set("bob", Some(Relation::Spouse), Some(1290));
    set("cy", Some(Relation::Child), Some(1300));
    assert_eq!(set("dee", Some(Relation::Child), None), Vec::new());

    let found = set("cy", Some(Relation::Child), Some(1299));
    let early = (CHILD_BORN_BEFORE_HEAD, vec!["smiths", "cy", "ann"]);
    assert_eq!(summary(&found), [early]);
    assert_eq!(
        found[0].numbers,
        BTreeMap::from([("child", 1299), ("head", 1300)])
    );

    // A head may have several spouses.
    assert_eq!(set("cy", Some(Relation::Spouse), None), Vec::new());

    set("cy", None, None);
    let found = set("ann", Some(Relation::Kin), None);
    assert_eq!(summary(&found), [(HEAD_WITH_RELATION, vec!["ann"])]);
    set("ann", None, None);

    // Bob is a spouse, Cy gives nothing and Dee is a dependant, which a monastery's members are.
    set("dee", Some(Relation::Dependant), None);
    let monks = layers.actors.households.handle("monks").unwrap();
    for person in ["bob", "cy", "dee"] {
        edit(&mut layers.actors.persons, person, |_, row| {
            row.household = monks;
        });
    }
    edit(&mut layers.actors.households, "monks", |_, row| {
        row.size = None
    });
    assert_eq!(
        summary(&findings(&layers)),
        [(INSTITUTIONAL_HOUSEHOLD_WITH_KIN, vec!["monks", "bob"])]
    );
}

#[test]
fn a_person_gives_each_dimension_once() {
    let mut layers = upper();
    edit(&mut layers.actors.persons, "ann", |_, row| {
        row.statuses.push(PersonStatus {
            dimension: id("freedom"),
            status: id("serf"),
        });
    });
    let finding = only(&layers);
    assert_eq!(finding.code, STATUS_DIMENSION_TWICE);
    assert_eq!(
        finding.numbers,
        BTreeMap::from([("first", 0), ("second", 2)])
    );
}

#[test]
fn a_subjects_ruleset_keys_are_reported_before_its_rules_of_loading() {
    let mut layers = upper();
    edit(&mut layers.actors.persons, "ann", |_, row| {
        row.statuses = vec![
            PersonStatus {
                dimension: id("freedom"),
                status: id("free"),
            },
            PersonStatus {
                dimension: id("freedom"),
                status: id("nope"),
            },
        ];
    });
    let found = validate(&layers, Some(&fixture_ruleset()));
    assert_eq!(
        summary(&found),
        [
            (UNKNOWN_RULESET_KEY, vec!["ann"]),
            (STATUS_DIMENSION_TWICE, vec!["ann"]),
        ]
    );
}

#[test]
fn an_entry_of_the_gazetteer_has_a_name_and_names_something_once() {
    let mut layers = upper();
    edit(&mut layers.gazetteer, "ward-name", |_, row| {
        row.name.clear();
        row.of.clear();
    });
    assert_eq!(
        summary(&findings(&layers)),
        [
            (NAME_EMPTY, vec!["ward-name"]),
            (NAME_NAMES_NOTHING, vec!["ward-name"]),
        ]
    );

    // One entry names the lane twice, and two entries name the stub.
    let mut layers = upper();
    let lane = layers.physical.streets.segments.handle("lane").unwrap();
    let stub = layers.physical.streets.segments.handle("stub").unwrap();
    edit(&mut layers.gazetteer, "lane-name", |_, row| {
        row.of.push(Named::StreetSegment(lane));
    });
    edit(&mut layers.gazetteer, "ward-name", |_, row| {
        row.of.push(Named::StreetSegment(stub));
    });
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (FEATURE_NAMED_TWICE, vec!["lane", "lane-name"]),
            (FEATURE_NAMED_TWICE, vec!["stub", "lane-name", "ward-name"]),
        ]
    );
    assert_eq!(found[0].numbers, BTreeMap::from([("names", 2)]));
    assert_eq!(
        found[0].message,
        "The street segment `lane` is named 2 times by the entry `lane-name` of the gazetteer, \
         and a feature has at most one name. Keep one, and remove the others."
    );
    assert!(
        found[1]
            .message
            .contains("by the entries `lane-name`, `ward-name` of")
    );
}

#[test]
fn a_finish_has_one_factor_of_at_most_a_thousand() {
    let mut layers = upper();
    for (feature, finish, factor) in [
        ("less-ochre", "ochre", 0),
        ("more-ochre", "ochre", 250),
        ("more-pink", "pink", 1000),
    ] {
        let finish = id(finish);
        let row = FinishRow { finish, factor };
        layers.finishes.insert(id(feature), (canon(), row)).unwrap();
    }
    let finding = only(&layers);
    assert_eq!(finding.severity, Severity::Error);
    assert_eq!(finding.code, FINISH_GIVEN_TWICE);
    assert_eq!(finding.features, vec![id("less-ochre"), id("more-ochre")]);
    assert_eq!(
        finding.message,
        "The finish `ochre` is given by `less-ochre`, `more-ochre`, and a finish has at most one \
         factor. Keep one, and remove the others."
    );

    // An edit that gives another finish is found again.
    let mut validation = exact(&layers, None);
    edit(&mut layers.finishes, "less-ochre", |_, row| {
        row.finish = id("pink");
    });
    revalidate(&mut validation, &layers, None, &["less-ochre"]);
    assert_eq!(
        summary(&validation.findings()),
        [(FINISH_GIVEN_TWICE, vec!["less-ochre", "more-pink"])]
    );
    layers.finishes.remove_id("less-ochre").unwrap();
    revalidate(&mut validation, &layers, None, &["less-ochre"]);
    assert_eq!(validation.findings(), Vec::new());

    edit(&mut layers.finishes, "more-pink", |_, row| {
        row.factor = 1001;
    });
    let finding = only(&layers);
    assert_eq!(finding.code, FINISH_FACTOR_TOO_HIGH);
    assert_eq!(finding.features, vec![id("more-pink")]);
    assert_eq!(finding.numbers, BTreeMap::from([("factor", 1001)]));
    assert_eq!(
        finding.message,
        "The finish `more-pink` has a `factor` of 1001, and the most is 1000. Lower it."
    );
}

/// Revalidates after a change to the features `changed`, without changing the ruleset, and checks
/// that the findings are those of a full validation.
fn revalidate(
    validation: &mut Validation,
    layers: &Layers,
    ruleset: Option<&Ruleset>,
    changed: &[&str],
) {
    let change = Change::features(changed.iter().map(|text| id(text)));
    revalidate_with(validation, layers, ruleset, &change);
}

#[test]
fn incremental_validation_matches_a_full_validation_after_each_topological_edit() {
    let ruleset = fixture_ruleset();
    let ruleset = Some(&ruleset);
    let mut layers = upper();
    let mut validation = exact(&layers, ruleset);
    assert!(validation.findings().is_empty());

    // The household is removed: its persons' references dangle, and putting a household of the
    // same identifier back does not mend them, since they name the one removed.
    let (frame, row) = {
        let households = &layers.actors.households;
        households
            .get(households.handle("smiths").unwrap())
            .unwrap()
    };
    layers.actors.households.remove_id("smiths").unwrap();
    revalidate(&mut validation, &layers, ruleset, &["smiths"]);
    assert_eq!(
        summary(&validation.findings()),
        [
            (DANGLING_REFERENCE, vec!["ann"]),
            (DANGLING_REFERENCE, vec!["bob"]),
            (DANGLING_REFERENCE, vec!["floor-let"]),
            (DANGLING_REFERENCE, vec!["forge"]),
        ]
    );
    let smiths = layers
        .actors
        .households
        .insert(id("smiths"), (frame, row))
        .unwrap();
    revalidate(&mut validation, &layers, ruleset, &["smiths"]);
    for person in ["ann", "bob"] {
        edit(&mut layers.actors.persons, person, |_, row| {
            row.household = smiths
        });
    }
    revalidate(&mut validation, &layers, ruleset, &["ann", "bob"]);
    let smiths = Party::Household(smiths);
    edit(&mut layers.holdings, "floor-let", |_, row| {
        row.holder = Holder::Party(smiths);
    });
    edit(&mut layers.establishments, "forge", |_, row| {
        row.operator = Operator::Party(smiths);
    });
    revalidate(&mut validation, &layers, ruleset, &["floor-let", "forge"]);
    assert!(validation.findings().is_empty());

    // Bob comes to head the smiths beside Ann, and the household, which did not change, is
    // rechecked.
    edit(&mut layers.actors.persons, "bob", |_, row| row.head = true);
    revalidate(&mut validation, &layers, ruleset, &["bob"]);
    assert_eq!(
        summary(&validation.findings()),
        [(HOUSEHOLD_TWO_HEADS, vec!["smiths", "ann", "bob"])]
    );
    layers.actors.persons.remove_id("bob").unwrap();
    revalidate(&mut validation, &layers, ruleset, &["bob"]);
    assert!(validation.findings().is_empty());

    // The town comes to be within the ward, which is within the town: the ward is rechecked,
    // though it did not change. The town's ring is not within the ward's either.
    let ward = layers.physical.districts.handle("ward").unwrap();
    edit(&mut layers.physical.districts, "town", |_, row| {
        row.within = Some(ward)
    });
    revalidate(&mut validation, &layers, ruleset, &["town"]);
    assert_eq!(
        summary(&validation.findings()),
        [
            (
                crate::validate::geometry::DISTRICT_NOT_WITHIN,
                vec!["town", "ward"]
            ),
            (REFERENCE_CYCLE, vec!["town", "ward"]),
            (REFERENCE_CYCLE, vec!["ward", "town"]),
        ]
    );
    edit(&mut layers.physical.districts, "town", |_, row| {
        row.within = None
    });
    revalidate(&mut validation, &layers, ruleset, &["town"]);
    assert!(validation.findings().is_empty());

    // A second entry names the ward, which is rechecked though it did not change.
    let ward = layers.physical.districts.handle("ward").unwrap();
    edit(&mut layers.gazetteer, "lane-name", |_, row| {
        row.of.push(Named::District(ward))
    });
    revalidate(&mut validation, &layers, ruleset, &["lane-name"]);
    assert_eq!(
        summary(&validation.findings()),
        [(FEATURE_NAMED_TWICE, vec!["ward", "lane-name", "ward-name"])]
    );
    layers.gazetteer.remove_id("ward-name").unwrap();
    revalidate(&mut validation, &layers, ruleset, &["ward-name"]);
    assert!(validation.findings().is_empty());

    // The city block's generation goes back, and its generated features are rechecked; then a
    // generated parcel is given a scope, and the scope is added.
    edit(
        &mut layers.physical.cadastre.city_blocks,
        "block",
        |_, row| row.generation = 0,
    );
    revalidate(&mut validation, &layers, ruleset, &["block"]);
    assert_eq!(validation.findings().len(), 4);
    edit(
        &mut layers.physical.cadastre.city_blocks,
        "block",
        |_, row| row.generation = 1,
    );
    revalidate(&mut validation, &layers, ruleset, &["block"]);
    let parcels = &mut layers.physical.cadastre.parcels;
    let (frame, row) = parcels.get(parcels.handle("block-g1-0").unwrap()).unwrap();
    parcels
        .insert(id("yard-g1-0"), (frame, row.clone()))
        .unwrap();
    revalidate(&mut validation, &layers, ruleset, &["yard-g1-0"]);
    // The copy overlaps the parcel it copies, which is reported until the end.
    let overlap = (PARCELS_OVERLAP, vec!["block", "block-g1-0", "yard-g1-0"]);
    assert_eq!(
        summary(&validation.findings()),
        [overlap.clone(), (SCOPE_NOT_A_CITY_BLOCK, vec!["yard-g1-0"])]
    );
    let blocks = &mut layers.physical.cadastre.city_blocks;
    let (frame, block) = blocks.get(blocks.handle("block").unwrap()).unwrap();
    blocks.insert(id("yard"), (frame, block)).unwrap();
    revalidate(&mut validation, &layers, ruleset, &["yard"]);
    assert_eq!(
        summary(&validation.findings()),
        [
            overlap.clone(),
            (GENERATED_OUTSIDE_SCOPE, vec!["yard-g1-0", "block", "yard"])
        ]
    );

    // A rural unit is given the identifier of an actor, and then removed.
    let units = &mut layers.region.rural_units;
    let (frame, unit) = units.get(units.handle("vale").unwrap()).unwrap();
    units.insert(id("lord"), (frame, unit)).unwrap();
    revalidate(&mut validation, &layers, ruleset, &["lord"]);
    assert_eq!(
        summary(&validation.findings())[2..],
        [
            (DUPLICATE_IDENTIFIER, vec!["lord"]),
            (DUPLICATE_IDENTIFIER, vec!["lord"]),
        ]
    );
    layers.region.rural_units.remove_id("lord").unwrap();
    revalidate(&mut validation, &layers, ruleset, &["lord"]);
    assert_eq!(validation.findings().len(), 2);

    // The ruleset is taken away, and the key it did not declare is no longer reported.
    edit(&mut layers.dwellings, "house-floor", |_, row| {
        row.share = id("loft")
    });
    revalidate(&mut validation, &layers, ruleset, &["house-floor"]);
    assert!(summary(&validation.findings()).contains(&(UNKNOWN_RULESET_KEY, vec!["house-floor"])));
    let change = Change {
        features: Vec::new(),
        ruleset: true,
    };
    revalidate_with(&mut validation, &layers, None, &change);
    assert!(!summary(&validation.findings()).contains(&(UNKNOWN_RULESET_KEY, vec!["house-floor"])));
}

#[test]
fn incremental_validation_matches_a_full_validation_over_random_topological_edits() {
    let ruleset = fixture_ruleset();
    let mut given = true;
    let mut layers = with_spur();
    let mut validation = exact(&layers, Some(&ruleset));
    let mut sequence = Sequence(23);
    let mut seen = BTreeSet::new();
    let pick = |sequence: &mut Sequence, from: &[&'static str]| {
        from[usize::try_from(sequence.below(from.len() as u64)).unwrap()]
    };
    let districts = ["far", "town", "ward"];
    let actors = ["abbey", "lord"];
    let persons = ["ann", "bob", "cy"];
    let households = ["monks", "smiths"];
    let names = ["lane", "stub", "ward", "vale", "ann"];
    for _ in 0..800 {
        let mut change = Change::default();
        match sequence.below(15) {
            // A district is put within another, or within none.
            0 => {
                let district = pick(&mut sequence, &districts);
                let within = pick(&mut sequence, &districts);
                let table = &mut layers.physical.districts;
                let within = (sequence.below(3) > 0)
                    .then(|| table.handle(within))
                    .flatten();
                if table.handle(district).is_some() {
                    edit(table, district, |_, row| row.within = within);
                    change.features.push(id(district));
                }
            }
            // A district is removed or put back.
            1 => {
                let district = pick(&mut sequence, &districts);
                let table = &mut layers.physical.districts;
                if table.remove_id(district).is_none() {
                    let row = crate::layers::districts::DistrictRow {
                        within: None,
                        ring: vec![
                            crate::geom::Point::new(0, 0),
                            crate::geom::Point::new(9, 0),
                            crate::geom::Point::new(9, 9),
                        ],
                    };
                    table.insert(id(district), (canon(), row)).unwrap();
                }
                change.features.push(id(district));
            }
            // An actor answers to another, or to none.
            2 => {
                let actor = pick(&mut sequence, &actors);
                let overlord = pick(&mut sequence, &actors);
                let table = &mut layers.actors.actors;
                let overlord = (sequence.below(2) == 0)
                    .then(|| table.handle(overlord))
                    .flatten();
                edit(table, actor, |_, row| row.overlord = overlord);
                change.features.push(id(actor));
            }
            // A person joins a household, heads it or not, or is removed.
            3 => {
                let person = pick(&mut sequence, &persons);
                let household = pick(&mut sequence, &households);
                let household = layers.actors.households.handle(household).unwrap();
                let head = sequence.below(2) == 0;
                // Cy is a child older than anyone else who may head the household.
                let (relation, born) = match person {
                    "cy" => (Relation::Child, 1290),
                    _ => (Relation::Spouse, 1300),
                };
                let table = &mut layers.actors.persons;
                match table.handle(person) {
                    Some(handle) if sequence.below(4) == 0 => {
                        table.remove(handle);
                    }
                    Some(_) => edit(table, person, |_, row| {
                        row.household = household;
                        row.head = head;
                        row.relation = Some(relation);
                        row.born = Some(born);
                    }),
                    None => {
                        let row = PersonRow {
                            household,
                            head,
                            relation: Some(relation),
                            sex: Sex::Female,
                            born: Some(born),
                            statuses: Vec::new(),
                            occupation: None,
                        };
                        table.insert(id(person), (canon(), row)).unwrap();
                    }
                }
                change.features.push(id(person));
            }
            // A household's size changes.
            4 => {
                let household = pick(&mut sequence, &households);
                let size = u32::try_from(sequence.below(4)).unwrap();
                edit(&mut layers.actors.households, household, |_, row| {
                    row.size = Some(size);
                });
                change.features.push(id(household));
            }
            // An entry of the gazetteer names other features.
            5 => {
                let entry = pick(&mut sequence, &["lane-name", "ward-name"]);
                let count = sequence.below(3);
                let beneath = layers.beneath();
                let of: Vec<Named> = (0..count)
                    .filter_map(|_| Named::resolve(beneath, pick(&mut sequence, &names)))
                    .collect();
                edit(&mut layers.gazetteer, entry, |_, row| row.of = of);
                change.features.push(id(entry));
            }
            // The city block's generation changes.
            6 => {
                let generation = u32::try_from(sequence.below(3)).unwrap();
                edit(
                    &mut layers.physical.cadastre.city_blocks,
                    "block",
                    |_, row| {
                        row.generation = generation;
                    },
                );
                change.features.push(id("block"));
            }
            // A person's status is given in one dimension or another.
            7 => {
                let dimension = pick(&mut sequence, &["freedom", "estate", "town"]);
                let status = pick(
                    &mut sequence,
                    &["free", "serf", "noble", "burgess", "thrall"],
                );
                if layers.actors.persons.handle("ann").is_some() {
                    edit(&mut layers.actors.persons, "ann", |_, row| {
                        row.statuses = vec![PersonStatus {
                            dimension: id(dimension),
                            status: id(status),
                        }];
                    });
                    change.features.push(id("ann"));
                }
            }
            // A node of the lane and the stub moves, changing their lengths.
            8 => {
                let at = Point::new(
                    30 + i32::try_from(sequence.below(30)).unwrap(),
                    60 + i32::try_from(sequence.below(80)).unwrap(),
                );
                edit(&mut layers.physical.streets.nodes, "b", |_, row| row.0 = at);
                change.features.push(id("b"));
            }
            // The house has an entrance along a segment, or none.
            9 => {
                let segment = pick(&mut sequence, &["lane", "stub", "spur"]);
                let along = layers.physical.streets.segments.handle(segment).unwrap();
                let offset = u32::try_from(sequence.below(120)).unwrap();
                let entrances = (sequence.below(3) > 0)
                    .then_some(Position {
                        along,
                        side: Side::Right,
                        offset,
                    })
                    .into_iter()
                    .collect();
                edit(&mut layers.physical.structures, "house", |_, row| {
                    row.entrances = entrances;
                });
                change.features.push(id("house"));
            }
            // The plot has a span of frontage along the lane or the stub.
            10 => {
                let segment = pick(&mut sequence, &["lane", "stub"]);
                let along = layers.physical.streets.segments.handle(segment).unwrap();
                let side = [Side::Left, Side::Right, Side::Right][sequence.below(3) as usize];
                let from = u32::try_from(sequence.below(60)).unwrap();
                let to = u32::try_from(sequence.below(120)).unwrap();
                edit(&mut layers.physical.cadastre.parcels, "plot", |_, row| {
                    row.frontage = vec![Span {
                        along,
                        side,
                        from,
                        to,
                    }];
                });
                change.features.push(id("plot"));
            }
            // The corner parcel tiles the block, leaves part of it, overlaps the plot or lies
            // partly outside, or the house stands on the plot or off it.
            11 => {
                let rings: [&[(i32, i32)]; 4] = [
                    &[(70, 0), (90, 0), (90, 20), (70, 20)],
                    &[(70, 0), (80, 0), (80, 20), (70, 20)],
                    &[(60, 0), (90, 0), (90, 20), (70, 20)],
                    &[(70, 0), (100, 0), (100, 20), (70, 20)],
                ];
                if sequence.below(4) == 0 {
                    let footprint = pick(&mut sequence, &["on", "off"]);
                    edit(&mut layers.physical.structures, "house", |_, row| {
                        row.footprint = if footprint == "on" {
                            points(&[(50, 0), (70, 0), (70, 20)])
                        } else {
                            points(&[(50, 0), (80, 0), (70, 20)])
                        };
                    });
                    change.features.push(id("house"));
                } else {
                    let ring = points(rings[sequence.below(4) as usize]);
                    edit(&mut layers.physical.cadastre.parcels, "corner", |_, row| {
                        row.ring = ring;
                    });
                    change.features.push(id("corner"));
                }
            }
            // The spur's node `c` has the gate, the tower or no gate; the spur starts at `c` or
            // `b`; or the gate is placed along the wall or the tower.
            12 => {
                let fortifications = &layers.physical.fortifications;
                let gate = fortifications.handle("gate").unwrap();
                let tower = fortifications.handle("tower").unwrap();
                let wall = fortifications.handle("wall").unwrap();
                match sequence.below(3) {
                    0 => {
                        let to = [Some(gate), Some(tower), None][sequence.below(3) as usize];
                        edit(&mut layers.physical.streets.nodes, "c", |_, row| row.1 = to);
                        change.features.push(id("c"));
                    }
                    1 => {
                        let node = pick(&mut sequence, &["b", "c"]);
                        let from = layers.physical.streets.nodes.handle(node).unwrap();
                        edit(&mut layers.physical.streets.segments, "spur", |_, row| {
                            row.from = from;
                        });
                        change.features.push(id("spur"));
                    }
                    _ => {
                        let along = [wall, wall, tower][sequence.below(3) as usize];
                        let offset = u32::try_from(sequence.below(120)).unwrap();
                        edit(&mut layers.physical.fortifications, "gate", |_, row| {
                            row.shape = FortificationShape::On(Position {
                                along,
                                side: Side::Centre,
                                offset,
                            });
                        });
                        change.features.push(id("gate"));
                    }
                }
            }
            // The house's floor or its height changes.
            13 => {
                if sequence.below(2) == 0 {
                    let floor_area = u32::try_from(sequence.below(9)).unwrap();
                    edit(&mut layers.dwellings, "house-floor", |_, row| {
                        row.floor_area = floor_area;
                    });
                    change.features.push(id("house-floor"));
                } else {
                    let height = u32::try_from(sequence.below(900)).unwrap();
                    edit(&mut layers.physical.structures, "house", |_, row| {
                        row.height = height;
                    });
                    change.features.push(id("house"));
                }
            }
            // The ruleset is given or taken away.
            _ => {
                given = !given;
                change.ruleset = true;
            }
        }
        let ruleset = given.then_some(&ruleset);
        revalidate_with(&mut validation, &layers, ruleset, &change);
        seen.extend(validation.findings().iter().map(|f| f.code));
    }
    for code in [
        DANGLING_REFERENCE,
        REFERENCE_CYCLE,
        GENERATION_NOT_REACHED,
        HOUSEHOLD_SIZE_ZERO,
        HOUSEHOLD_TWO_HEADS,
        INSTITUTIONAL_HOUSEHOLD_WITH_KIN,
        CHILD_BORN_BEFORE_HEAD,
        HEAD_WITH_RELATION,
        HOUSEHOLD_MORE_PERSONS_THAN_SIZE,
        NAME_NAMES_NOTHING,
        FEATURE_NAMED_TWICE,
        UNKNOWN_RULESET_KEY,
        STATUS_NOT_IN_DIMENSION,
        POSITION_BEYOND_END,
        POSITION_NOT_ON_LINE,
        GATE_NOT_PLACED_ON_WALL,
        SPAN_EMPTY,
        SPAN_BEYOND_END,
        PARCEL_OUTSIDE_BLOCK,
        PARCELS_OVERLAP,
        BLOCK_NOT_TILED,
        STRUCTURE_OFF_PARCEL,
        FRONTAGE_OFF_PARCEL_EDGE,
        DWELLINGS_EXCEED_STRUCTURE,
        NODE_WITHOUT_STREET,
        STREET_GRAPH_DISCONNECTED,
    ] {
        assert!(seen.contains(code), "{code} was never found");
    }
}

#[test]
fn the_references_of_holdings_and_establishments_are_checked() {
    // Each object, superior, holder, premises and operator, removed.
    let mut layers = upper();
    layers.dwellings.remove_id("house-floor").unwrap();
    layers.holdings.remove_id("vale-demesne").unwrap();
    layers.actors.actors.remove_id("lord").unwrap();
    let abbey = layers.actors.actors.handle("abbey").unwrap();
    edit(&mut layers.actors.actors, "abbey", |_, row| {
        row.overlord = None
    });
    let block_g1_0 = layers
        .physical
        .cadastre
        .parcels
        .handle("block-g1-0")
        .unwrap();
    edit(&mut layers.establishments, "block-g1-3", |_, row| {
        row.premises = Premises::Parcel(block_g1_0);
        row.operator = Operator::Party(Party::Actor(abbey));
    });
    edit(&mut layers.holdings, "floor-let", |_, row| {
        row.holder = Holder::Party(Party::Actor(abbey));
    });
    layers
        .physical
        .cadastre
        .parcels
        .remove_id("block-g1-0")
        .unwrap();
    layers.actors.actors.remove_id("abbey").unwrap();
    layers.actors.households.remove_id("smiths").unwrap();
    let found: Vec<Finding> = findings(&layers)
        .into_iter()
        .filter(|f| f.code == DANGLING_REFERENCE && f.features[0].as_str() != "monks")
        .collect();
    let fields: Vec<(&str, String)> = found
        .iter()
        .map(|f| {
            let field = f.message.split('`').nth(3).unwrap().to_owned();
            (f.features[0].as_str(), field)
        })
        .collect();
    let expected = [
        ("block-g1-1", "parcel"),
        ("ann", "household"),
        ("bob", "household"),
        ("floor-let", "dwelling"),
        ("floor-let", "holder"),
        ("plot-freehold", "holder"),
        ("vale-fields", "held_of"),
        ("block-g1-3", "parcel"),
        ("block-g1-3", "operator"),
        ("forge", "operator"),
    ];
    let expected: Vec<(&str, String)> = expected
        .iter()
        .map(|(feature, field)| (*feature, (*field).to_owned()))
        .collect();
    assert_eq!(fields, expected);
    assert!(
        found[4]
            .message
            .contains("names in `holder` a corporate actor")
    );
    assert!(found[9].message.contains("names in `operator` a household"));

    // A rural unit held, removed.
    let mut layers = upper();
    layers.holdings.remove_id("vale-fields").unwrap();
    layers.region.routes.remove_id("vale-road").unwrap();
    layers.region.channels.remove_id("leat").unwrap();
    edit(&mut layers.actors.actors, "abbey", |_, row| {
        row.jurisdiction.truncate(1)
    });
    layers.region.rural_units.remove_id("vale").unwrap();
    assert_eq!(
        summary(&findings(&layers)),
        [(DANGLING_REFERENCE, vec!["vale-demesne"])]
    );
}

#[test]
fn holdings_held_of_one_another_are_a_cycle() {
    let mut layers = upper();
    let floor_let = layers.holdings.handle("floor-let").unwrap();
    edit(&mut layers.holdings, "plot-freehold", |_, row| {
        row.held_of = Some(floor_let);
    });
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (REFERENCE_CYCLE, vec!["floor-let", "plot-freehold"]),
            (REFERENCE_CYCLE, vec!["plot-freehold", "floor-let"]),
        ]
    );
    assert!(found[0].message.contains("through `held_of`"));
}

#[test]
fn the_land_and_class_of_a_holding_are_resolved_against_the_ruleset() {
    let ruleset = fixture_ruleset();
    let mut layers = upper();
    edit(&mut layers.holdings, "vale-fields", |_, row| {
        if let HoldingObject::RuralUnit(_, Some(land)) = &mut row.object {
            land.kind = id("wood");
        }
        if let Holder::Open(open) = &mut row.holder {
            open.class = Some(id("baron"));
        }
    });
    assert_eq!(findings(&layers), Vec::new());
    let found = validate(&layers, Some(&ruleset));
    assert_eq!(
        summary(&found),
        [
            (UNKNOWN_RULESET_KEY, vec!["vale-fields"]),
            (UNKNOWN_RULESET_KEY, vec!["vale-fields"]),
        ]
    );
    assert!(found[0].message.contains("`wood` in `land`"));
    assert!(found[0].message.contains("production.json"));
    assert!(found[1].message.contains("`baron` in `class`"));
}

#[test]
fn incremental_validation_matches_a_full_validation_after_edits_to_holdings_and_establishments() {
    let ruleset = fixture_ruleset();
    let ruleset = Some(&ruleset);
    let mut layers = upper();
    let mut validation = exact(&layers, ruleset);
    assert!(validation.findings().is_empty());

    // The freehold comes to be held of the tenancy held of it, and both are rechecked.
    let floor_let = layers.holdings.handle("floor-let").unwrap();
    edit(&mut layers.holdings, "plot-freehold", |_, row| {
        row.held_of = Some(floor_let);
    });
    revalidate(&mut validation, &layers, ruleset, &["plot-freehold"]);
    assert_eq!(validation.findings().len(), 2);
    edit(&mut layers.holdings, "plot-freehold", |_, row| {
        row.held_of = None
    });
    revalidate(&mut validation, &layers, ruleset, &["plot-freehold"]);
    assert!(validation.findings().is_empty());

    // The floor of the house is removed, and the holding of it reports it.
    let (frame, row) = {
        let dwellings = &layers.dwellings;
        dwellings
            .get(dwellings.handle("house-floor").unwrap())
            .unwrap()
    };
    layers.dwellings.remove_id("house-floor").unwrap();
    revalidate(&mut validation, &layers, ruleset, &["house-floor"]);
    assert_eq!(
        summary(&validation.findings()),
        [(DANGLING_REFERENCE, vec!["floor-let"])]
    );
    let floor = layers
        .dwellings
        .insert(id("house-floor"), (frame, row))
        .unwrap();
    edit(&mut layers.holdings, "floor-let", |_, row| {
        row.object = HoldingObject::Dwelling(floor);
    });
    revalidate(
        &mut validation,
        &layers,
        ruleset,
        &["house-floor", "floor-let"],
    );
    assert!(validation.findings().is_empty());

    // The generated bakery moves to the plot, which another city block holds.
    let blocks = &mut layers.physical.cadastre.city_blocks;
    let (frame, block) = blocks.get(blocks.handle("block").unwrap()).unwrap();
    let yard = blocks.insert(id("yard"), (frame, block)).unwrap();
    revalidate(&mut validation, &layers, ruleset, &["yard"]);
    edit(&mut layers.physical.cadastre.parcels, "plot", |_, row| {
        row.city_block = yard;
    });
    revalidate(&mut validation, &layers, ruleset, &["plot"]);
    let before = validation.findings().len();
    let plot = layers.physical.cadastre.parcels.handle("plot").unwrap();
    edit(&mut layers.establishments, "block-g1-3", |_, row| {
        row.premises = Premises::Parcel(plot);
    });
    revalidate(&mut validation, &layers, ruleset, &["block-g1-3"]);
    assert!(
        summary(&validation.findings())
            .contains(&(GENERATED_OUTSIDE_SCOPE, vec!["block-g1-3", "yard", "block"]))
    );
    assert_eq!(validation.findings().len(), before + 1);

    // The open fields' class is one the ruleset does not declare.
    edit(&mut layers.holdings, "vale-fields", |_, row| {
        if let Holder::Open(open) = &mut row.holder {
            open.class = Some(id("baron"));
        }
    });
    revalidate(&mut validation, &layers, ruleset, &["vale-fields"]);
    assert!(summary(&validation.findings()).contains(&(UNKNOWN_RULESET_KEY, vec!["vale-fields"])));
}

#[test]
fn every_layer_has_a_word() {
    assert_eq!(kind(0), "district");
    assert_eq!(kind(LAYERS.len() - 2), "entry of the gazetteer");
    assert_eq!(kind(LAYERS.len() - 1), "finish");
}

/// The points of a ring or a line.
fn points(of: &[(i32, i32)]) -> Vec<Point> {
    of.iter().map(|&(x, y)| Point::new(x, y)).collect()
}

/// The city of [`UPPER`] with the lane's entrance on the house at `offset`.
fn with_entrance(offset: u32) -> Layers {
    let mut layers = upper();
    let lane = layers.physical.streets.segments.handle("lane").unwrap();
    edit(&mut layers.physical.structures, "house", |_, row| {
        row.entrances = vec![Position {
            along: lane,
            side: Side::Right,
            offset,
        }];
    });
    layers
}

#[test]
fn a_position_lies_within_the_line_it_lies_along() {
    // The lane bends through [45, 50], and each of its two pieces measures 50 dm.
    assert_eq!(findings(&with_entrance(100)), Vec::new());
    let finding = only(&with_entrance(101));
    assert_eq!(finding.code, POSITION_BEYOND_END);
    assert_eq!(finding.features, vec![id("house"), id("lane")]);
    assert_eq!(
        finding.numbers,
        BTreeMap::from([("index", 0), ("offset", 101), ("length", 100)])
    );
    assert_eq!(
        finding.message,
        "The structure `house` has an entrance, at index 0 of `entrances`, at the offset 101 along \
         the street segment `lane`, which is 100 dm long. Give an offset within the segment."
    );

    // The wall is 100 dm long.
    let mut layers = upper();
    edit(&mut layers.physical.fortifications, "gate", |_, row| {
        if let FortificationShape::On(on) = &mut row.shape {
            on.offset = 101;
        }
    });
    let finding = only(&layers);
    assert_eq!(finding.code, POSITION_BEYOND_END);
    assert_eq!(finding.features, vec![id("gate"), id("wall")]);
    assert_eq!(
        finding.numbers,
        BTreeMap::from([("offset", 101), ("length", 100)])
    );
}

#[test]
fn a_fortification_is_placed_on_a_line_and_a_gate_on_a_wall() {
    let mut layers = upper();
    let tower = layers.physical.fortifications.handle("tower").unwrap();
    edit(&mut layers.physical.fortifications, "gate", |_, row| {
        if let FortificationShape::On(on) = &mut row.shape {
            on.along = tower;
        }
    });
    let finding = only(&layers);
    assert_eq!(finding.code, POSITION_NOT_ON_LINE);
    assert_eq!(finding.features, vec![id("gate"), id("tower")]);
    assert!(finding.numbers.is_empty());
    assert!(
        finding
            .message
            .starts_with("The fortification `gate` is placed `on` the fortification `tower`")
    );

    // A node's gate stands in a wall; the tower stands on its own.
    let mut layers = upper();
    let gate = layers.physical.fortifications.handle("gate").unwrap();
    edit(&mut layers.physical.streets.nodes, "a", |_, row| {
        row.1 = Some(gate);
    });
    assert_eq!(findings(&layers), Vec::new());
    edit(&mut layers.physical.streets.nodes, "a", |_, row| {
        row.1 = Some(tower);
    });
    let finding = only(&layers);
    assert_eq!(finding.code, GATE_NOT_PLACED_ON_WALL);
    assert_eq!(finding.features, vec![id("a"), id("tower")]);
    assert_eq!(
        finding.message,
        "The street node `a` has the gate `tower`, which is not placed `on` a wall, and a street \
         passes through a gate in a wall. Place the gate on the wall, or remove the node's `gate`."
    );
}

/// The city of [`UPPER`] with the plot's frontage the one span `span` along the stub, which runs
/// north from `a` at [40, 0] to `b` at [40, 100], 30 dm wide, 10 dm west of the plot.
fn with_frontage(side: Side, from: u32, to: u32) -> Layers {
    let mut layers = upper();
    let stub = layers.physical.streets.segments.handle("stub").unwrap();
    edit(&mut layers.physical.cadastre.parcels, "plot", |_, row| {
        row.frontage = vec![Span {
            along: stub,
            side,
            from,
            to,
        }];
    });
    layers
}

#[test]
fn a_span_ends_after_it_starts_and_within_its_line() {
    assert_eq!(findings(&with_frontage(Side::Right, 0, 10)), Vec::new());

    let finding = only(&with_frontage(Side::Right, 10, 10));
    assert_eq!(finding.code, SPAN_EMPTY);
    assert_eq!(finding.features, vec![id("plot"), id("stub")]);
    assert_eq!(
        finding.numbers,
        BTreeMap::from([("index", 0), ("from", 10), ("to", 10)])
    );

    let found = findings(&with_frontage(Side::Right, 101, 0));
    assert_eq!(
        summary(&found),
        [
            (SPAN_EMPTY, vec!["plot", "stub"]),
            (SPAN_BEYOND_END, vec!["plot", "stub"]),
        ]
    );
    assert_eq!(
        found[1].numbers,
        BTreeMap::from([("index", 0), ("from", 101), ("to", 0), ("length", 100)])
    );
    assert_eq!(
        found[1].message,
        "The parcel `plot` has a span of frontage, at index 0 of `frontage`, from 101 to 0 along \
         the street segment `stub`, which is 100 dm long. Keep the span within the segment."
    );
}

#[test]
fn a_frontage_lies_along_its_parcels_edge_on_its_side_of_the_street() {
    // Half the width and 1 m is 25 dm. The point at 10 dm lies 14 dm from the plot's corner, and
    // the point at 40 dm lies 35 dm from its edge.
    assert_eq!(findings(&with_frontage(Side::Right, 0, 10)), Vec::new());
    let finding = only(&with_frontage(Side::Right, 0, 40));
    assert_eq!(finding.code, FRONTAGE_OFF_PARCEL_EDGE);
    assert_eq!(finding.features, vec![id("plot"), id("stub")]);
    assert_eq!(finding.numbers, BTreeMap::from([("index", 0)]));
    assert_eq!(
        finding.message,
        "The parcel `plot` has a span of frontage, at index 0 of `frontage`, along the street \
         segment `stub`, whose point at the offset 40 lies more than half the street's width and \
         1 m from the parcel's edge. Give the span of the street the parcel faces."
    );

    // The plot lies east of the stub, on its right.
    let finding = only(&with_frontage(Side::Left, 0, 10));
    assert_eq!(finding.code, FRONTAGE_OFF_PARCEL_EDGE);
    assert!(
        finding
            .message
            .contains("on its left side, but the parcel lies on its right side")
    );
    assert_eq!(findings(&with_frontage(Side::Centre, 0, 10)), Vec::new());

    // A parcel at the head of the stub, a dead end, has its centroid on the line through the
    // stub, so it lies on neither side, and either side may be given.
    for side in [Side::Left, Side::Right] {
        let mut layers = upper();
        let ring = points(&[(30, 110), (50, 110), (50, 130), (30, 130)]);
        let block = layers
            .physical
            .cadastre
            .city_blocks
            .insert(
                id("head"),
                (
                    canon(),
                    CityBlockRow {
                        generation: 0,
                        ring: ring.clone(),
                    },
                ),
            )
            .unwrap();
        let stub = layers.physical.streets.segments.handle("stub").unwrap();
        let row = ParcelRow {
            city_block: block,
            frontage: vec![Span {
                along: stub,
                side,
                from: 90,
                to: 100,
            }],
            ring,
            points: Vec::new(),
        };
        let parcels = &mut layers.physical.cadastre.parcels;
        parcels.insert(id("head-plot"), (canon(), row)).unwrap();
        assert_eq!(findings(&layers), Vec::new());
    }

    // A wider street reaches further.
    let mut layers = with_frontage(Side::Right, 0, 40);
    edit(&mut layers.physical.streets.segments, "stub", |_, row| {
        row.width = 60;
    });
    assert_eq!(findings(&layers), Vec::new());
}

#[test]
fn the_point_at_an_offset_is_rounded_to_the_nearest_decimetre() {
    let line = points(&[(0, 0), (3, 1), (3, 1), (3, 11)]);
    // The first piece measures 3 dm, so the offset 1 is a third of the way along it.
    assert_eq!(cadastre::point_at(&line, 0), Some(Point::new(0, 0)));
    assert_eq!(cadastre::point_at(&line, 1), Some(Point::new(1, 0)));
    assert_eq!(cadastre::point_at(&line, 2), Some(Point::new(2, 1)));
    assert_eq!(cadastre::point_at(&line, 3), Some(Point::new(3, 1)));
    assert_eq!(cadastre::point_at(&line, 13), Some(Point::new(3, 11)));
    assert_eq!(cadastre::point_at(&line, 14), None);
    assert_eq!(
        cadastre::point_at(&points(&[(5, 5)]), 0),
        Some(Point::new(5, 5))
    );
}

/// The city of [`UPPER`] with the corner parcel's ring `ring`.
fn with_corner(ring: &[(i32, i32)]) -> Layers {
    let mut layers = upper();
    edit(&mut layers.physical.cadastre.parcels, "corner", |_, row| {
        row.ring = points(ring);
    });
    layers
}

#[test]
fn the_parcels_of_a_city_block_tile_it() {
    let finding = only(&with_corner(&[(70, 0), (80, 0), (80, 20), (70, 20)]));
    assert_eq!(finding.code, BLOCK_NOT_TILED);
    assert_eq!(finding.features, vec![id("block")]);
    assert_eq!(finding.numbers, BTreeMap::from([("uncovered", 200)]));
    assert_eq!(
        finding.message,
        "The city block `block` is not covered by its parcels: 200 dm² of it lies in none. Add a \
         parcel there, or move the edges of its parcels or of the city block."
    );
    // A sliver of 9.5 dm² is rounded up.
    let finding = only(&with_corner(&[
        (70, 0),
        (90, 0),
        (90, 19),
        (71, 20),
        (70, 20),
    ]));
    assert_eq!(finding.numbers, BTreeMap::from([("uncovered", 10)]));

    // Overlapping parcels are reported in pairs, and the coverage is not measured.
    let finding = only(&with_corner(&[(60, 0), (90, 0), (90, 20), (70, 20)]));
    assert_eq!(finding.code, PARCELS_OVERLAP);
    assert_eq!(
        finding.features,
        vec![id("block"), id("corner"), id("plot")]
    );
    assert_eq!(
        finding.message,
        "The parcels `corner` and `plot` of the city block `block` overlap, and a city block's \
         parcels divide it without overlapping. Move their rings apart."
    );

    // A parcel outside its city block reports it, and the coverage is not measured.
    let finding = only(&with_corner(&[(70, 0), (100, 0), (100, 20), (70, 20)]));
    assert_eq!(finding.code, PARCEL_OUTSIDE_BLOCK);
    assert_eq!(finding.features, vec![id("corner"), id("block")]);
    assert_eq!(
        finding.message,
        "The parcel `corner` does not lie within its city block `block`. Move its ring inside the \
         city block's, or name the city block it lies in."
    );

    // A parcel whose ring is not simple has a finding of geometry, and the others are not
    // compared with it.
    let found = findings(&with_corner(&[(70, 0), (90, 20), (90, 0), (70, 20)]));
    assert_eq!(
        summary(&found),
        [(
            crate::validate::geometry::RING_SELF_INTERSECTION,
            vec!["corner"]
        )]
    );

    // A city block with no parcels has not been divided.
    let mut layers = upper();
    let blocks = &mut layers.physical.cadastre.city_blocks;
    let (frame, row) = blocks.get(blocks.handle("block").unwrap()).unwrap();
    blocks.insert(id("empty"), (frame, row)).unwrap();
    assert_eq!(findings(&layers), Vec::new());
}

#[test]
fn a_structure_stands_on_its_parcel_and_its_dwellings_fit_in_it() {
    let mut layers = upper();
    edit(&mut layers.physical.structures, "house", |_, row| {
        row.footprint = points(&[(50, 0), (80, 0), (70, 20)]);
    });
    let finding = only(&layers);
    assert_eq!(finding.code, STRUCTURE_OFF_PARCEL);
    assert_eq!(finding.features, vec![id("house"), id("plot")]);
    assert_eq!(
        finding.message,
        "The structure `house` does not stand within its parcel `plot`. Move its footprint inside \
         the parcel's ring, or name the parcel it stands on."
    );

    // The house's footprint is 2 m², on 3 storeys of its 600 cm.
    let mut layers = upper();
    edit(&mut layers.dwellings, "house-floor", |_, row| {
        row.floor_area = 7;
    });
    let finding = only(&layers);
    assert_eq!(finding.code, DWELLINGS_EXCEED_STRUCTURE);
    assert_eq!(finding.features, vec![id("house"), id("house-floor")]);
    assert_eq!(
        finding.numbers,
        BTreeMap::from([("floor_area", 7), ("capacity", 6)])
    );
    assert_eq!(
        finding.message,
        "The structure `house` has dwellings of 7 m² of floor in all, but holds 6 m²: 2 m² of \
         footprint on each of 3 storeys, one for each 200 cm of its height. Make its dwellings \
         smaller, or the structure larger."
    );

    // A structure lower than 200 cm has one storey, and every dwelling in it counts.
    let mut layers = upper();
    edit(&mut layers.physical.structures, "house", |_, row| {
        row.height = 150;
    });
    let house = layers.physical.structures.handle("house").unwrap();
    let row = DwellingRow {
        structure: house,
        share: id("room"),
        floor_area: 1,
    };
    layers
        .dwellings
        .insert(id("house-room"), (canon(), row))
        .unwrap();
    let finding = only(&layers);
    assert_eq!(
        finding.features,
        vec![id("house"), id("house-floor"), id("house-room")]
    );
    assert_eq!(
        finding.numbers,
        BTreeMap::from([("floor_area", 7), ("capacity", 2)])
    );
    assert!(finding.message.contains("on each of 1 storey,"));
}

/// The city of [`UPPER`] with a spur from `c`, whose gate is the gate in the wall, to `d`, apart
/// from the lane and the stub.
fn with_spur() -> Layers {
    let mut layers = upper();
    let gate = layers.physical.fortifications.handle("gate").unwrap();
    let nodes = &mut layers.physical.streets.nodes;
    let c = nodes
        .insert(id("c"), (canon(), (Point::new(40, 200), Some(gate))))
        .unwrap();
    let d = nodes
        .insert(id("d"), (canon(), (Point::new(40, 300), None)))
        .unwrap();
    let row = StreetSegmentRow {
        from: c,
        to: d,
        kind: id("road"),
        works: Vec::new(),
        rank: None,
        width: 30,
        via: Vec::new(),
    };
    layers
        .physical
        .streets
        .segments
        .insert(id("spur"), (canon(), row))
        .unwrap();
    layers
}

#[test]
fn gateways_gates_entrances_and_frontages_are_reached_through_one_street_graph() {
    // The gateway at `a` and the gate at `c` are in two parts with one such node each, and the
    // first by identifier is kept.
    let layers = with_spur();
    let finding = only(&layers);
    assert_eq!(finding.code, STREET_GRAPH_DISCONNECTED);
    assert_eq!(finding.features, vec![id("c")]);
    assert_eq!(finding.numbers, BTreeMap::from([("parts", 2)]));
    assert_eq!(
        finding.message,
        "The street graph is in 2 parts, and every gateway, gate, entrance and frontage must be \
         reached from every other. The nodes `c` are not joined by streets to `a`. Join the parts \
         with street segments."
    );

    // An entrance on the spur makes both its nodes needed, so its part is kept.
    let mut layers = with_spur();
    let spur = layers.physical.streets.segments.handle("spur").unwrap();
    edit(&mut layers.physical.structures, "house", |_, row| {
        row.entrances = vec![Position {
            along: spur,
            side: Side::Left,
            offset: 0,
        }];
    });
    let finding = only(&layers);
    assert_eq!(finding.features, vec![id("a")]);
    assert!(
        finding
            .message
            .contains("`a` are not joined by streets to `c` and 1 other.")
    );

    // A third part. A needed node with no segments is not a part, and has a finding of its own.
    let mut layers = with_spur();
    let gate = layers.physical.fortifications.handle("gate").unwrap();
    let nodes = &mut layers.physical.streets.nodes;
    let e = nodes
        .insert(id("e"), (canon(), (Point::new(40, 400), Some(gate))))
        .unwrap();
    let f = nodes
        .insert(id("f"), (canon(), (Point::new(40, 500), Some(gate))))
        .unwrap();
    nodes
        .insert(id("lone"), (canon(), (Point::new(40, 600), Some(gate))))
        .unwrap();
    let row = StreetSegmentRow {
        from: e,
        to: f,
        kind: id("ferry"),
        works: Vec::new(),
        rank: None,
        width: 30,
        via: Vec::new(),
    };
    let segments = &mut layers.physical.streets.segments;
    segments.insert(id("ferry"), (canon(), row)).unwrap();
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (NODE_WITHOUT_STREET, vec!["lone", "gate"]),
            (STREET_GRAPH_DISCONNECTED, vec!["a", "c"]),
        ]
    );
    let finding = &found[1];
    assert_eq!(finding.numbers, BTreeMap::from([("parts", 3)]));
    assert!(
        finding
            .message
            .contains("The nodes `a`; `c` are not joined by streets to `e` and 1 other.")
    );

    // A segment of any kind joins the parts.
    let mut layers = with_spur();
    let b = layers.physical.streets.nodes.handle("b").unwrap();
    let c = layers.physical.streets.nodes.handle("c").unwrap();
    edit(&mut layers.physical.streets.segments, "spur", |_, row| {
        row.from = b;
        row.to = c;
    });
    assert_eq!(findings(&layers), Vec::new());
}

#[test]
fn a_street_reaches_every_gate_and_gateway_of_a_city_with_streets() {
    // The gate's node `c` has no segment when the spur leaves from `b`.
    let mut layers = with_spur();
    let nodes = &layers.physical.streets.nodes;
    let (b, c) = (nodes.handle("b").unwrap(), nodes.handle("c").unwrap());
    edit(&mut layers.physical.streets.segments, "spur", |_, row| {
        row.from = b;
    });
    let finding = only(&layers);
    assert_eq!(finding.severity, Severity::Error);
    assert_eq!(finding.code, NODE_WITHOUT_STREET);
    assert_eq!(finding.features, vec![id("c"), id("gate")]);
    assert!(finding.numbers.is_empty());
    assert_eq!(
        finding.message,
        "No street segment starts or ends at the street node `c` of `gate`, so no street leads \
         there. Join the node to the streets with a street segment."
    );

    // A gateway at the node is named with the gate, and is enough without it.
    edit(&mut layers.region.gateways, "landing", |_, row| {
        row.node = c;
    });
    let summary_of = |layers: &Layers| {
        let found = findings(layers);
        let features = found.iter().map(|f| f.features.clone());
        assert!(found.iter().all(|f| f.code == NODE_WITHOUT_STREET));
        features.collect::<Vec<_>>()
    };
    assert_eq!(
        summary_of(&layers),
        [vec![id("c"), id("gate"), id("landing")]]
    );
    edit(&mut layers.physical.streets.nodes, "c", |_, row| {
        row.1 = None;
    });
    assert_eq!(summary_of(&layers), [vec![id("c"), id("landing")]]);

    // A node without a gate or gateway may stand alone.
    let a = layers.physical.streets.nodes.handle("a").unwrap();
    edit(&mut layers.region.gateways, "landing", |_, row| {
        row.node = a;
    });
    assert_eq!(findings(&layers), Vec::new());

    // A segment whose other node is gone still reaches the gate, and only its reference is wrong.
    let mut layers = with_spur();
    layers.physical.streets.nodes.remove_id("d").unwrap();
    assert_eq!(
        summary(&findings(&layers)),
        [(DANGLING_REFERENCE, vec!["spur"])]
    );

    // A city without streets has no finding for its gates and gateways.
    let mut layers = with_spur();
    for segment in ["lane", "stub", "spur"] {
        let segments = &mut layers.physical.streets.segments;
        segments.remove_id(segment).unwrap();
    }
    let found = findings(&layers);
    assert!(found.iter().all(|f| f.code != NODE_WITHOUT_STREET));
}

#[test]
fn incremental_validation_matches_a_full_validation_after_edits_to_lines_parcels_and_streets() {
    let mut layers = with_entrance(100);
    let mut validation = exact(&layers, None);
    assert!(validation.findings().is_empty());

    // Moving `b` lengthens the stub and shortens the lane, so that the house's entrance is
    // beyond the lane's end. Only `b` changes.
    edit(&mut layers.physical.streets.nodes, "b", |_, row| {
        row.0 = Point::new(40, 90);
    });
    revalidate(&mut validation, &layers, None, &["b"]);
    assert_eq!(
        summary(&validation.findings()),
        [(POSITION_BEYOND_END, vec!["house", "lane"])]
    );
    edit(&mut layers.physical.streets.nodes, "b", |_, row| {
        row.0 = Point::new(40, 100);
    });
    revalidate(&mut validation, &layers, None, &["b"]);
    assert!(validation.findings().is_empty());

    // The wall shortens under its gate.
    edit(&mut layers.physical.fortifications, "wall", |_, row| {
        row.shape = FortificationShape::Shape(crate::layers::Shape::Line {
            line: points(&[(0, 100), (30, 100)]),
            width: 5,
        });
    });
    revalidate(&mut validation, &layers, None, &["wall"]);
    assert_eq!(
        summary(&validation.findings()),
        [(POSITION_BEYOND_END, vec!["gate", "wall"])]
    );

    // The corner parcel shrinks, and then is removed and put back.
    let corner = {
        let parcels = &layers.physical.cadastre.parcels;
        parcels.get(parcels.handle("corner").unwrap()).unwrap()
    };
    edit(&mut layers.physical.cadastre.parcels, "corner", |_, row| {
        row.ring = points(&[(70, 0), (80, 0), (80, 20), (70, 20)]);
    });
    revalidate(&mut validation, &layers, None, &["corner"]);
    assert!(summary(&validation.findings()).contains(&(BLOCK_NOT_TILED, vec!["block"])));
    layers
        .physical
        .cadastre
        .parcels
        .remove_id("corner")
        .unwrap();
    revalidate(&mut validation, &layers, None, &["corner"]);
    layers
        .physical
        .cadastre
        .parcels
        .insert(id("corner"), corner)
        .unwrap();
    revalidate(&mut validation, &layers, None, &["corner"]);
    assert!(!summary(&validation.findings()).contains(&(BLOCK_NOT_TILED, vec!["block"])));

    // A dwelling is added to the house, and the house is lowered.
    let house = layers.physical.structures.handle("house").unwrap();
    let row = DwellingRow {
        structure: house,
        share: id("room"),
        floor_area: 1,
    };
    layers
        .dwellings
        .insert(id("house-room"), (canon(), row))
        .unwrap();
    revalidate(&mut validation, &layers, None, &["house-room"]);
    assert!(summary(&validation.findings()).contains(&(
        DWELLINGS_EXCEED_STRUCTURE,
        vec!["house", "house-floor", "house-room"]
    )));
    edit(&mut layers.dwellings, "house-room", |_, row| {
        row.floor_area = 0
    });
    revalidate(&mut validation, &layers, None, &["house-room"]);
    edit(&mut layers.physical.structures, "house", |_, row| {
        row.height = 300
    });
    revalidate(&mut validation, &layers, None, &["house"]);
    assert!(summary(&validation.findings()).contains(&(
        DWELLINGS_EXCEED_STRUCTURE,
        vec!["house", "house-floor", "house-room"]
    )));

    // The lane and the stub are removed, so that the gateway's node has no segments.
    layers.physical.streets.segments.remove_id("lane").unwrap();
    layers.physical.streets.segments.remove_id("stub").unwrap();
    revalidate(&mut validation, &layers, None, &["lane", "stub"]);
    assert!(
        !validation
            .findings()
            .iter()
            .any(|f| [NODE_WITHOUT_STREET, STREET_GRAPH_DISCONNECTED].contains(&f.code))
    );
}

#[test]
fn kinds_of_work_and_materials_are_resolved_against_the_ruleset() {
    let mut layers = upper();
    edit(&mut layers.physical.structures, "house", |_, row| {
        row.kind = id("bridge");
    });
    edit(&mut layers.physical.structures, "block-g1-1", |_, row| {
        row.roof = Some(id("slate"));
        row.wall = Some(id("brick"));
    });
    edit(&mut layers.physical.fortifications, "gate", |_, row| {
        row.kind = id("postern");
    });
    edit(&mut layers.physical.fortifications, "tower", |_, row| {
        row.kind = id("well");
    });
    // Without a ruleset, nothing is found.
    assert_eq!(findings(&layers), Vec::new());

    let found = validate(&layers, Some(&fixture_ruleset()));
    assert_eq!(
        summary(&found),
        [
            (UNKNOWN_RULESET_KEY, vec!["gate"]),
            (KIND_OF_WORK_MISPLACED, vec!["tower"]),
            (MATERIAL_NOT_ALLOWED, vec!["block-g1-1"]),
            (UNKNOWN_RULESET_KEY, vec!["block-g1-1"]),
            (KIND_OF_WORK_MISPLACED, vec!["house"]),
        ]
    );
    assert_eq!(
        found[0].message,
        "The fortification `gate` gives `postern` in `kind`, which the ruleset does not declare \
         among its kinds of work in settlements.json. Use a declared key, or declare it."
    );
    assert_eq!(
        found[1].message,
        "The fortification `tower` gives `well` in `kind`, which is a water feature rather than \
         a fortification. Give a kind of work that is a fortification."
    );
    assert_eq!(
        found[4].message,
        "The structure `house` gives `bridge` in `kind`, which is a work on a street segment and \
         does not stand on a parcel. Give a building type or open ground."
    );
    assert_eq!(
        found[2].message,
        "The structure `block-g1-1` gives `slate` in `roof`, which its building type `house` does \
         not allow: it allows `tile`, `thatch`. Give one of them, or remove `roof` for the type's \
         default."
    );
    assert_eq!(
        found[3].message,
        "The structure `block-g1-1` gives `brick` in `wall`, which the ruleset does not declare \
         among its materials in settlements.json. Use a declared key, or declare it."
    );

    // Open ground has no roof or walls.
    let mut layers = upper();
    edit(&mut layers.physical.structures, "house", |_, row| {
        row.kind = id("market-place");
        row.wall = Some(id("stone"));
    });
    edit(&mut layers.establishments, "forge", |_, row| {
        row.kind = id("market");
    });
    edit(&mut layers.dwellings, "house-floor", |_, row| {
        row.share = id("house");
    });
    let found = validate(&layers, Some(&fixture_ruleset()));
    assert_eq!(
        summary(&found),
        [
            (MATERIAL_NOT_ALLOWED, vec!["house"]),
            (SHARE_NOT_IN_BUILDING_TYPE, vec!["house-floor", "house"]),
        ]
    );
    assert_eq!(
        found[0].message,
        "The structure `house` gives `stone` in `wall`, but its kind `market-place` is open \
         ground, which has no wall. Remove `wall`."
    );
}

#[test]
fn a_structure_houses_the_dwellings_and_establishments_its_kind_of_work_lists() {
    let mut layers = upper();
    edit(&mut layers.physical.structures, "block-g1-1", |_, row| {
        row.kind = id("great-house");
    });
    let found = validate(&layers, Some(&fixture_ruleset()));
    assert_eq!(
        summary(&found),
        [
            (SHARE_NOT_IN_BUILDING_TYPE, vec!["block-g1-2", "block-g1-1"]),
            (ESTABLISHMENT_NOT_HOUSED, vec!["block-g1-3", "block-g1-1"]),
        ]
    );
    assert_eq!(
        found[0].message,
        "The dwelling `block-g1-2` gives `room` in `share`, and its structure `block-g1-1` is of \
         the kind `great-house`, which is not divided into dwellings of that share. Give a share \
         the kind lists, or a structure of a kind that lists it."
    );
    assert_eq!(
        found[1].message,
        "The establishment `block-g1-3` is of the kind `bakery`, and its structure `block-g1-1` \
         is of the kind `great-house`, which does not house it. Put it in a structure of a kind \
         that houses it, or list `bakery` among the kind's establishments."
    );

    // A structure of an undeclared kind, or one that does not stand on a parcel, is reported
    // itself, and not by what is in it.
    for kind in ["palace", "well"] {
        let mut layers = upper();
        edit(&mut layers.physical.structures, "block-g1-1", |_, row| {
            row.kind = id(kind);
        });
        let found = validate(&layers, Some(&fixture_ruleset()));
        assert_eq!(summary(&found).len(), 1);
        assert_eq!(found[0].features, vec![id("block-g1-1")]);
    }
}

#[test]
fn a_building_types_storeys_hold_the_storeys_its_height_gives() {
    // The house's footprint is 2 m². At 1200 cm it would have 6 storeys, but a house has at most
    // 4.
    let mut layers = upper();
    edit(&mut layers.physical.structures, "house", |_, row| {
        row.height = 1200;
    });
    edit(&mut layers.dwellings, "house-floor", |_, row| {
        row.floor_area = 9;
    });
    assert_eq!(findings(&layers), Vec::new());
    let found = validate(&layers, Some(&fixture_ruleset()));
    assert_eq!(
        summary(&found),
        [(DWELLINGS_EXCEED_STRUCTURE, vec!["house", "house-floor"])]
    );
    assert_eq!(
        found[0].numbers,
        BTreeMap::from([("floor_area", 9), ("capacity", 8)])
    );
    assert_eq!(
        found[0].message,
        "The structure `house` has dwellings of 9 m² of floor in all, but holds 8 m²: 2 m² of \
         footprint on each of 4 storeys, one for each 200 cm of its height, at least 1 and at \
         most 4 for its building type `house`. Make its dwellings smaller, or the structure \
         larger."
    );

    // A great house of 300 cm has the 2 storeys a great house has at least.
    let mut layers = upper();
    edit(&mut layers.physical.structures, "house", |_, row| {
        row.kind = id("great-house");
        row.height = 300;
    });
    edit(&mut layers.dwellings, "house-floor", |_, row| {
        row.share = id("house");
        row.floor_area = 4;
    });
    edit(&mut layers.establishments, "forge", |_, row| {
        row.kind = id("mercery");
    });
    assert_eq!(validate(&layers, Some(&fixture_ruleset())), Vec::new());
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [(DWELLINGS_EXCEED_STRUCTURE, vec!["house", "house-floor"])]
    );
}

#[test]
fn a_street_segments_rank_is_a_declared_street_rank() {
    let segments = |lane_rank: &str| {
        with_files(&[(
            "authored/street-segments.jsonl",
            &format!(
                "{{\"id\":\"lane\",\"status\":\"canon\",\"from\":\"a\",\"to\":\"b\",\"kind\":\"road\",\
                 \"rank\":\"{lane_rank}\",\"width\":30,\"via\":[[45,50]]}}\n\
                 {{\"id\":\"stub\",\"status\":\"canon\",\"from\":\"a\",\"to\":\"b\",\"kind\":\"road\",\
                 \"width\":30}}\n"
            ),
        )])
    };
    let ruleset = fixture_ruleset();
    assert_eq!(validate(&segments("lane"), Some(&ruleset)), Vec::new());
    let found = validate(&segments("alley"), Some(&ruleset));
    assert_eq!(summary(&found), [(UNKNOWN_RULESET_KEY, vec!["lane"])]);
    assert_eq!(
        found[0].message,
        "The street segment `lane` gives `alley` in `rank`, which the ruleset does not declare \
         among its street ranks in settlements.json. Use a declared key, or declare it."
    );
}

#[test]
fn a_waters_kind_is_a_declared_kind_of_water() {
    let mut layers = upper();
    edit(&mut layers.physical.water, "brook", |_, row| {
        row.kind = id("sluice");
    });
    let found = validate(&layers, Some(&fixture_ruleset()));
    assert_eq!(summary(&found), [(UNKNOWN_RULESET_KEY, vec!["brook"])]);
    assert_eq!(
        found[0].message,
        "The water `brook` gives `sluice` in `kind`, which the ruleset does not declare among \
         its kinds of water in settlements.json. Use a declared key, or declare it."
    );
    // A ruleset without water networks declares no kind of water.
    let mut ruleset = fixture_ruleset();
    ruleset.mechanisms.settlements.water = None;
    let found = validate(&upper(), Some(&ruleset));
    assert_eq!(
        summary(&found),
        [
            (UNKNOWN_RULESET_KEY, vec!["brook"]),
            (UNKNOWN_RULESET_KEY, vec!["pond"]),
            (UNKNOWN_RULESET_KEY, vec!["river-g1-0"]),
            (UNKNOWN_RULESET_KEY, vec!["well"]),
            (UNKNOWN_RULESET_KEY, vec!["leat"]),
            (UNKNOWN_RULESET_KEY, vec!["spring"]),
        ]
    );
}

#[test]
fn point_works_are_checked_on_their_parcel_and_against_the_ruleset() {
    let mut layers = upper();
    let ruleset = fixture_ruleset();
    edit(&mut layers.physical.cadastre.parcels, "plot", |_, row| {
        row.points.push(PointWork {
            kind: id("cesspit"),
            at: Point::new(60, 5),
        });
    });
    assert!(validate(&layers, Some(&ruleset)).is_empty());
    edit(&mut layers.physical.cadastre.parcels, "plot", |_, row| {
        row.points[0].kind = id("house");
        row.points[0].at = Point::new(70, 10);
        row.points.push(PointWork {
            kind: id("unknown"),
            at: Point::new(60, 15),
        });
    });
    let found = validate(&layers, Some(&ruleset));
    assert_eq!(
        summary(&found),
        [
            (UNKNOWN_RULESET_KEY, vec!["plot"]),
            (KIND_OF_WORK_MISPLACED, vec!["plot"]),
            (POINT_WORK_OFF_PARCEL, vec!["plot"]),
        ]
    );
    assert_eq!(found[2].numbers["index"], 1);
    assert_eq!(
        summary(&validate(&layers, None)),
        [(POINT_WORK_OFF_PARCEL, vec!["plot"])]
    );
    edit(&mut layers.physical.cadastre.parcels, "plot", |_, row| {
        row.points[1].at = Point::new(crate::geom::COORD_LIMIT + 1, 0);
    });
    assert_eq!(
        summary(&validate(&layers, None)),
        [(
            crate::validate::geometry::COORDINATE_BEYOND_LIMIT,
            vec!["plot"]
        )]
    );
}

#[test]
fn region_channels_allow_source_kinds_only_when_unfed() {
    let mut layers = upper();
    let ruleset = fixture_ruleset();
    assert!(validate(&layers, Some(&ruleset)).is_empty());

    let mut validation = exact(&layers, None);
    edit(&mut layers.region.channels, "leat", |_, row| {
        row.kind = id("sluice");
    });
    validation.revalidate(
        &layers,
        Some(&ruleset),
        &Change {
            ruleset: true,
            ..Change::default()
        },
    );
    assert_eq!(
        summary(&validation.findings()),
        [(UNKNOWN_RULESET_KEY, vec!["leat"])]
    );

    edit(&mut layers.region.channels, "leat", |_, row| {
        row.kind = id("spring");
    });
    assert_eq!(
        summary(&validate(&layers, Some(&ruleset))),
        [(WATER_KIND_NOT_CHANNEL, vec!["leat"])]
    );

    edit(&mut layers.region.channels, "leat", |_, row| {
        row.kind = id("canal");
    });
    edit(&mut layers.region.channels, "spring", |_, row| {
        row.kind = id("pond");
    });
    assert_eq!(
        summary(&validate(&layers, Some(&ruleset))),
        [(WATER_KIND_NOT_CHANNEL, vec!["spring"])]
    );
}

#[test]
fn a_work_at_a_point_is_not_a_structure() {
    let mut layers = upper();
    edit(&mut layers.physical.structures, "house", |_, row| {
        row.kind = id("cesspit");
    });
    let found = validate(&layers, Some(&fixture_ruleset()));
    assert_eq!(summary(&found), [(KIND_OF_WORK_MISPLACED, vec!["house"])]);
    assert_eq!(
        found[0].message,
        "The structure `house` gives `cesspit` in `kind`, which is a work at a point and does not \
         stand on a parcel. Give a building type or open ground."
    );
}

//! Tests of tier 2, topology.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::document::{FeatureTable, Frame, Status};
use crate::layers::Layers;
use crate::layers::actors::{PersonRow, PersonStatus, Sex};
use crate::layers::fortifications::FortificationShape;
use crate::layers::gazetteer::Named;
use crate::layers::position::{Position, Side};
use crate::layers::region::LandArea;
use crate::ruleset::Ruleset;
use crate::table::Columns;
use crate::validate::tests::{
    Sequence, VALID, fixture_ruleset, id, revalidate_with, summary, with_files,
};
use crate::validate::{Change, Validation, validate};

/// The upper layers of a small city on the valid city of the framework's tests, with a city
/// block's generation of a parcel, a structure and a dwelling. It has no topological faults.
const UPPER: [(&str, &str); 13] = [
    (
        "authored/city-blocks.jsonl",
        "{\"id\":\"block\",\"status\":\"canon\",\"generation\":1,\"ring\":[[50,0],[90,0],[90,90]]}\n",
    ),
    (
        "generated/blocks/block.jsonl",
        concat!(
            "{\"id\":\"block-g1-0\",\"layer\":\"parcels\",\"status\":\"generated\",\"city_block\":\"block\",\"ring\":[[70,20],[90,20],[90,90]]}\n",
            "{\"id\":\"block-g1-1\",\"layer\":\"structures\",\"status\":\"generated\",\"parcel\":\"block-g1-0\",\"kind\":\"shed\",\"height\":300,\"footprint\":[[80,30],[85,30],[85,40]]}\n",
            "{\"id\":\"block-g1-2\",\"layer\":\"dwellings\",\"status\":\"generated\",\"structure\":\"block-g1-1\",\"share\":\"bed\",\"floor_area\":4}\n",
        ),
    ),
    (
        "authored/rural-units.jsonl",
        "{\"id\":\"vale\",\"status\":\"canon\",\"households\":10,\"land\":[{\"kind\":\"arable\",\"area\":1000},{\"kind\":\"meadow\",\"area\":500}]}\n",
    ),
    (
        "authored/gateways.jsonl",
        "{\"id\":\"landing\",\"status\":\"canon\",\"node\":\"a\"}\n",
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
        "{\"id\":\"house-floor\",\"status\":\"canon\",\"structure\":\"house\",\"share\":\"floor\",\"floor_area\":10}\n",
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
];

/// The city of [`UPPER`].
fn upper() -> Layers {
    with_files(&UPPER)
}

/// Replaces the frame and row of the feature `id` of `table` with what `f` makes of them.
fn edit<L, C: Columns + Clone>(
    table: &mut FeatureTable<L, C>,
    id: &str,
    f: impl FnOnce(&mut Frame, &mut C::Row),
) {
    let handle = table.handle(id).unwrap();
    let (mut frame, mut row) = table.get(handle).unwrap();
    f(&mut frame, &mut row);
    assert!(table.set(handle, (frame, row)));
}

/// The frame of an authored, canon feature.
fn canon() -> Frame {
    Frame {
        status: Status::Canon,
        external: None,
    }
}

/// The findings of a full validation, without a ruleset.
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
        ("block-g1-1", "entrances"),
        ("vale-road", "gateway"),
        ("vale-road", "legs"),
        ("leat", "fed_by"),
        ("leat", "fed_by_water"),
        ("leat", "feeds"),
        ("house-floor", "structure"),
        ("monks", "keeper"),
        ("smiths", "family_of"),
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
            "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"frontage\":[{\"along\":\"stub\",\"side\":\"left\",\"from\":0,\"to\":10}],\"ring\":[[50,0],[70,0],[70,20]]}\n",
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
            (REFERENCE_CYCLE, vec!["wall", "gate"]),
            (REFERENCE_CYCLE, vec!["leat", "spring"]),
            (REFERENCE_CYCLE, vec!["spring", "leat"]),
            (REFERENCE_CYCLE, vec!["abbey", "lord"]),
            (REFERENCE_CYCLE, vec!["lord", "abbey"]),
        ]
    );
    assert!(found[0].message.contains("through `fed_by`"));
    assert!(found[2].message.contains("through `on`"));
    assert!(found[6].message.contains("through `overlord`"));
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
    edit(&mut layers.region.rural_units, "vale", |_, row| {
        row.land[1].kind = id("fen");
    });
    edit(&mut layers.dwellings, "house-floor", |_, row| {
        row.share = id("loft")
    });
    edit(&mut layers.actors.households, "smiths", |_, row| {
        row.class = Some(id("merchant"));
    });
    edit(&mut layers.actors.persons, "ann", |_, row| {
        row.statuses = vec![
            PersonStatus {
                dimension: id("citizenship"),
                status: id("burgess"),
            },
            PersonStatus {
                dimension: id("freedom"),
                status: id("slave"),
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
            (UNKNOWN_RULESET_KEY, vec!["vale"]),
            (UNKNOWN_RULESET_KEY, vec!["house-floor"]),
            (UNKNOWN_RULESET_KEY, vec!["smiths"]),
            (UNKNOWN_RULESET_KEY, vec!["ann"]),
            (UNKNOWN_RULESET_KEY, vec!["ann"]),
            (STATUS_NOT_IN_DIMENSION, vec!["ann"]),
        ]
    );
    assert_eq!(
        found[0].message,
        "The rural unit `vale` gives `fen` in `land`, which the ruleset does not declare among \
         its kinds of land in production.json. Use a declared key, or declare it."
    );
    assert_eq!(found[0].numbers, BTreeMap::from([("index", 1)]));
    let found = &found[1..];
    assert_eq!(
        found[0].message,
        "The dwelling `house-floor` gives `loft` in `share`, which the ruleset does not declare \
         among its dwelling shares in society.json. Use a declared key, or declare it."
    );
    assert!(found[1].message.contains("`merchant` in `class`"));
    assert!(found[2].message.contains("among its dimensions of status"));
    assert_eq!(found[2].numbers, BTreeMap::from([("index", 0)]));
    assert!(found[3].message.contains("`slave` in `statuses`"));
    assert_eq!(found[3].numbers, BTreeMap::from([("index", 1)]));
    assert_eq!(
        found[4].message,
        "The person `ann` gives the status `serf` in the dimension `estate` in `statuses`, but it \
         is a status of the dimension `freedom`. Give it with its own dimension, or give a status \
         of `estate`."
    );
    assert_eq!(found[4].numbers, BTreeMap::from([("index", 2)]));
}

#[test]
fn only_features_with_ruleset_keys_to_resolve_read_the_ruleset() {
    assert!(!Validation::new(&with_files(&VALID), None).reads_ruleset());
    // A rural unit without land, a household without a class, and a person without statuses,
    // have no key to resolve.
    let files = [
        (
            "authored/rural-units.jsonl",
            "{\"id\":\"vale\",\"status\":\"canon\",\"households\":10}\n",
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
    let finding = only(&layers);
    assert_eq!(finding.code, SCOPE_NOT_A_CITY_BLOCK);
    assert_eq!(finding.features, vec![id("nowhere-g1-0")]);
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
    // The parcel lies in the yard, and so do the structure on it and the dwelling in that.
    assert_eq!(
        summary(&found),
        [
            (GENERATED_OUTSIDE_SCOPE, vec!["block-g1-0", "yard", "block"]),
            (GENERATED_OUTSIDE_SCOPE, vec!["block-g1-1", "yard", "block"]),
            (GENERATED_OUTSIDE_SCOPE, vec!["block-g1-2", "yard", "block"]),
        ]
    );
    assert!(found[2].message.starts_with(
        "The dwelling `block-g1-2` was generated by the city block `block` but lies in `yard`"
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
    let found = findings(&layers);
    assert_eq!(
        summary(&found),
        [
            (LAND_KIND_TWICE, vec!["vale"]),
            (ROUTE_WITHOUT_LEGS, vec!["vale-road"]),
            (JURISDICTION_PLACE_TWICE, vec!["abbey"]),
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
    let mut validation = Validation::new(&layers, ruleset);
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
    assert_eq!(validation.findings().len(), 3);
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
    assert_eq!(
        summary(&validation.findings()),
        [(SCOPE_NOT_A_CITY_BLOCK, vec!["yard-g1-0"])]
    );
    let blocks = &mut layers.physical.cadastre.city_blocks;
    let (frame, block) = blocks.get(blocks.handle("block").unwrap()).unwrap();
    blocks.insert(id("yard"), (frame, block)).unwrap();
    revalidate(&mut validation, &layers, ruleset, &["yard"]);
    assert_eq!(
        summary(&validation.findings()),
        [(GENERATED_OUTSIDE_SCOPE, vec!["yard-g1-0", "block", "yard"])]
    );

    // A rural unit is given the identifier of an actor, and then removed.
    let units = &mut layers.region.rural_units;
    let (frame, unit) = units.get(units.handle("vale").unwrap()).unwrap();
    units.insert(id("lord"), (frame, unit)).unwrap();
    revalidate(&mut validation, &layers, ruleset, &["lord"]);
    assert_eq!(
        summary(&validation.findings())[1..],
        [
            (DUPLICATE_IDENTIFIER, vec!["lord"]),
            (DUPLICATE_IDENTIFIER, vec!["lord"]),
        ]
    );
    layers.region.rural_units.remove_id("lord").unwrap();
    revalidate(&mut validation, &layers, ruleset, &["lord"]);
    assert_eq!(validation.findings().len(), 1);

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
    let mut layers = upper();
    let mut validation = Validation::new(&layers, Some(&ruleset));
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
    for _ in 0..500 {
        let mut change = Change::default();
        match sequence.below(9) {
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
                let table = &mut layers.actors.persons;
                match table.handle(person) {
                    Some(handle) if sequence.below(4) == 0 => {
                        table.remove(handle);
                    }
                    Some(_) => edit(table, person, |_, row| {
                        row.household = household;
                        row.head = head;
                    }),
                    None => {
                        let row = PersonRow {
                            household,
                            head,
                            sex: Sex::Female,
                            born: None,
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
                    &["free", "serf", "noble", "burgess", "slave"],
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
        HOUSEHOLD_MORE_PERSONS_THAN_SIZE,
        NAME_NAMES_NOTHING,
        FEATURE_NAMED_TWICE,
        UNKNOWN_RULESET_KEY,
        STATUS_NOT_IN_DIMENSION,
    ] {
        assert!(seen.contains(code), "{code} was never found");
    }
}

#[test]
fn every_layer_has_a_word() {
    assert_eq!(kind(0), "district");
    assert_eq!(kind(NAMES - 1), "person");
    assert_eq!(kind(NAMES), "entry of the gazetteer");
}

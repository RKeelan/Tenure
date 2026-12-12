//! Tests of the validation framework and of tier 1, geometry.

use std::collections::BTreeMap;

use super::geometry::*;
use super::*;
use crate::document::{Frame, ParsedDocument, Status};
use crate::finding::Severity;
use crate::geom::COORD_LIMIT;
use crate::layers::districts::DistrictRow;
use crate::layers::streets::StreetSegmentRow;

/// A small city with no geometric faults, using every layer and every form of shape. The terrace
/// runs clockwise, which a terrace may.
const VALID: [(&str, &str); 11] = [
    (
        "authored/districts.jsonl",
        concat!(
            "{\"id\":\"far\",\"status\":\"canon\",\"ring\":[[90000,90000],[91000,90000],[91000,91000]]}\n",
            "{\"id\":\"town\",\"status\":\"canon\",\"ring\":[[0,0],[1000,0],[1000,1000],[0,1000]]}\n",
            "{\"id\":\"ward\",\"status\":\"canon\",\"within\":\"town\",\"ring\":[[0,0],[500,0],[500,500],[0,500]]}\n",
        ),
    ),
    (
        "authored/terraces.jsonl",
        "{\"id\":\"platform\",\"status\":\"canon\",\"height\":-20,\"ring\":[[10,10],[10,20],[20,20],[20,10]]}\n",
    ),
    (
        "authored/spot-heights.jsonl",
        "{\"id\":\"spot\",\"status\":\"canon\",\"height\":5,\"at\":[90,90]}\n",
    ),
    (
        "authored/breaklines.jsonl",
        "{\"id\":\"bank\",\"status\":\"canon\",\"vertices\":[[30,0,1],[30,9,2],[35,9,2]]}\n",
    ),
    (
        "authored/water.jsonl",
        concat!(
            "{\"id\":\"brook\",\"status\":\"canon\",\"kind\":\"channel\",\"line\":[[0,0],[5,5],[5,5],[9,5]],\"width\":3}\n",
            "{\"id\":\"pond\",\"status\":\"canon\",\"kind\":\"pond\",\"ring\":[[0,0],[4,0],[4,4]]}\n",
            "{\"id\":\"well\",\"status\":\"canon\",\"kind\":\"well\",\"at\":[7,7]}\n",
        ),
    ),
    (
        "authored/fortifications.jsonl",
        concat!(
            "{\"id\":\"gate\",\"status\":\"canon\",\"kind\":\"gate\",\"on\":{\"along\":\"wall\",\"side\":\"centre\",\"offset\":40}}\n",
            "{\"id\":\"tower\",\"status\":\"canon\",\"kind\":\"tower\",\"ring\":[[0,0],[3,0],[3,3]]}\n",
            "{\"id\":\"wall\",\"status\":\"canon\",\"kind\":\"wall\",\"line\":[[0,100],[100,100]],\"width\":5}\n",
        ),
    ),
    (
        "authored/street-nodes.jsonl",
        concat!(
            "{\"id\":\"a\",\"status\":\"canon\",\"at\":[40,0]}\n",
            "{\"id\":\"b\",\"status\":\"canon\",\"at\":[40,100]}\n",
        ),
    ),
    (
        "authored/street-segments.jsonl",
        concat!(
            "{\"id\":\"lane\",\"status\":\"canon\",\"from\":\"a\",\"to\":\"b\",\"kind\":\"road\",\"width\":30,\"via\":[[45,50]]}\n",
            "{\"id\":\"stub\",\"status\":\"canon\",\"from\":\"a\",\"to\":\"b\",\"kind\":\"road\",\"width\":30}\n",
        ),
    ),
    (
        "authored/city-blocks.jsonl",
        "{\"id\":\"block\",\"status\":\"canon\",\"ring\":[[50,0],[90,0],[90,90]]}\n",
    ),
    (
        "authored/parcels.jsonl",
        "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[50,0],[70,0],[70,20]]}\n",
    ),
    (
        "authored/structures.jsonl",
        "{\"id\":\"house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":600,\"footprint\":[[52,0],[60,0],[60,5]]}\n",
    ),
];

/// The valid city with `file` replaced by `text`.
fn with(file: &str, text: &str) -> PhysicalLayers {
    let mut files: BTreeMap<String, Vec<u8>> = VALID
        .iter()
        .map(|(file, text)| ((*file).to_owned(), text.as_bytes().to_vec()))
        .collect();
    files.insert(file.to_owned(), text.as_bytes().to_vec());
    let mut document = ParsedDocument::from_files(files, &PHYSICAL_LAYERS).unwrap();
    PhysicalLayers::load(&mut document).unwrap()
}

fn valid() -> PhysicalLayers {
    with("authored/districts.jsonl", VALID[0].1)
}

fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

/// The codes of the findings and the features each concerns.
fn summary(findings: &[Finding]) -> Vec<(&'static str, Vec<&str>)> {
    findings
        .iter()
        .map(|f| (f.code, f.features.iter().map(Id::as_str).collect()))
        .collect()
}

/// The single finding of a city.
fn only(layers: &PhysicalLayers) -> Finding {
    let findings = validate(layers);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    findings.into_iter().next().unwrap()
}

#[test]
fn a_valid_city_has_no_findings() {
    assert_eq!(validate(&valid()), Vec::new());
}

#[test]
fn the_fixture_city_has_no_geometric_findings() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/city");
    let mut document =
        ParsedDocument::read_dir(std::path::Path::new(root), &crate::layers::LAYERS).unwrap();
    let layers = crate::layers::Layers::load(&mut document).unwrap().physical;
    assert_eq!(validate(&layers), Vec::new());
}

#[test]
fn a_clockwise_ring_is_reported() {
    let layers = with(
        "authored/structures.jsonl",
        "{\"id\":\"house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":600,\"footprint\":[[52,0],[60,5],[60,0]]}\n",
    );
    let finding = only(&layers);
    assert_eq!(finding.severity, Severity::Error);
    assert_eq!(finding.code, RING_CLOCKWISE);
    assert_eq!(finding.features, vec![id("house")]);
    assert!(finding.numbers.is_empty());
    assert_eq!(
        finding.message,
        "The footprint of structure `house` runs clockwise. Reverse the order of its vertices so \
         that they run counter-clockwise."
    );
}

#[test]
fn rings_with_too_few_vertices_or_zero_length_edges_are_reported() {
    let layers = with(
        "authored/city-blocks.jsonl",
        "{\"id\":\"block\",\"status\":\"canon\",\"ring\":[[50,0],[90,0]]}\n",
    );
    let finding = only(&layers);
    assert_eq!(finding.code, RING_TOO_FEW_VERTICES);
    assert_eq!(finding.numbers, BTreeMap::from([("vertices", 2)]));
    assert!(finding.message.contains("has 2 vertices"));

    let layers = with(
        "authored/parcels.jsonl",
        "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[50,0],[70,0],[70,20],[50,0]]}\n",
    );
    let finding = only(&layers);
    assert_eq!(finding.code, RING_ZERO_LENGTH_EDGE);
    assert_eq!(
        finding.numbers,
        BTreeMap::from([("edge", 3), ("x", 50), ("y", 0)])
    );
    assert!(finding.message.contains("vertices 3 and 0 both at [50, 0]"));
}

#[test]
fn a_self_intersecting_ring_is_reported_even_where_either_winding_is_allowed() {
    let layers = with(
        "authored/terraces.jsonl",
        "{\"id\":\"platform\",\"status\":\"canon\",\"height\":0,\"ring\":[[10,10],[20,20],[20,10],[10,20]]}\n",
    );
    let finding = only(&layers);
    assert_eq!(finding.code, RING_SELF_INTERSECTION);
    assert_eq!(finding.features, vec![id("platform")]);
    assert_eq!(
        finding.numbers,
        BTreeMap::from([("first", 0), ("second", 2)])
    );
}

#[test]
fn rings_of_water_and_fortifications_are_checked() {
    let layers = with(
        "authored/water.jsonl",
        "{\"id\":\"pond\",\"status\":\"canon\",\"kind\":\"pond\",\"ring\":[[0,0],[4,4],[4,0]]}\n",
    );
    assert_eq!(
        summary(&validate(&layers)),
        [(RING_CLOCKWISE, vec!["pond"])]
    );
    let layers = with(
        "authored/fortifications.jsonl",
        "{\"id\":\"tower\",\"status\":\"canon\",\"kind\":\"tower\",\"ring\":[[0,0],[3,3],[3,0]]}\n",
    );
    assert_eq!(
        summary(&validate(&layers)),
        [(RING_CLOCKWISE, vec!["tower"])]
    );
}

#[test]
fn lines_with_too_few_vertices_or_no_length_are_reported() {
    let layers = with(
        "authored/water.jsonl",
        concat!(
            "{\"id\":\"brook\",\"status\":\"canon\",\"kind\":\"channel\",\"line\":[[0,0]],\"width\":3}\n",
            "{\"id\":\"drain\",\"status\":\"canon\",\"kind\":\"channel\",\"line\":[],\"width\":3}\n",
            "{\"id\":\"leat\",\"status\":\"canon\",\"kind\":\"channel\",\"line\":[[5,5],[5,5]],\"width\":3}\n",
        ),
    );
    let findings = validate(&layers);
    assert_eq!(
        summary(&findings),
        [
            (LINE_TOO_FEW_VERTICES, vec!["brook"]),
            (LINE_TOO_FEW_VERTICES, vec!["drain"]),
            (LINE_ZERO_LENGTH, vec!["leat"]),
        ]
    );
    assert!(findings[0].message.contains("has 1 vertex."));
    assert!(findings[1].message.contains("has no vertices."));
    assert_eq!(findings[2].numbers, BTreeMap::from([("x", 5), ("y", 5)]));
}

#[test]
fn a_street_segment_between_nodes_at_one_point_has_no_length() {
    let layers = with(
        "authored/street-nodes.jsonl",
        concat!(
            "{\"id\":\"a\",\"status\":\"canon\",\"at\":[40,0]}\n",
            "{\"id\":\"b\",\"status\":\"canon\",\"at\":[40,0]}\n",
        ),
    );
    assert_eq!(
        summary(&validate(&layers)),
        [(LINE_ZERO_LENGTH, vec!["stub"])]
    );
}

#[test]
fn a_breakline_may_not_repeat_a_vertex_but_other_lines_may() {
    let layers = with(
        "authored/breaklines.jsonl",
        "{\"id\":\"bank\",\"status\":\"canon\",\"vertices\":[[30,0,1],[30,9,2],[30,9,2]]}\n",
    );
    let finding = only(&layers);
    assert_eq!(finding.code, LINE_REPEATED_VERTEX);
    assert_eq!(
        finding.numbers,
        BTreeMap::from([("vertex", 2), ("x", 30), ("y", 9)])
    );
    assert!(finding.message.contains("the same point as vertex 1"));
}

#[test]
fn a_district_outside_the_district_it_is_within_is_reported() {
    let layers = with(
        "authored/districts.jsonl",
        concat!(
            "{\"id\":\"town\",\"status\":\"canon\",\"ring\":[[0,0],[1000,0],[1000,1000],[0,1000]]}\n",
            "{\"id\":\"ward\",\"status\":\"canon\",\"within\":\"town\",\"ring\":[[500,500],[1500,500],[1500,1500]]}\n",
        ),
    );
    let finding = only(&layers);
    assert_eq!(finding.code, DISTRICT_NOT_WITHIN);
    assert_eq!(finding.features, vec![id("ward"), id("town")]);
}

#[test]
fn containment_is_not_decided_for_a_ring_that_is_not_simple() {
    // The ward is outside the town, but the town's ring is not simple, so only that is reported.
    let layers = with(
        "authored/districts.jsonl",
        concat!(
            "{\"id\":\"town\",\"status\":\"canon\",\"ring\":[[0,0],[1000,1000],[1000,0],[0,1000]]}\n",
            "{\"id\":\"ward\",\"status\":\"canon\",\"within\":\"town\",\"ring\":[[2000,0],[3000,0],[3000,1000]]}\n",
        ),
    );
    assert_eq!(
        summary(&validate(&layers)),
        [(RING_SELF_INTERSECTION, vec!["town"])]
    );
}

/// Replaces the ring of a district.
fn set_district(layers: &mut PhysicalLayers, district: &str, ring: Vec<Point>) {
    let table = &mut layers.districts;
    let handle = table.handle(district).unwrap();
    let (frame, row) = table.get(handle).unwrap();
    assert!(table.set(handle, (frame, DistrictRow { ring, ..row })));
}

fn square(x: i32, y: i32, side: i32) -> Vec<Point> {
    vec![
        Point::new(x, y),
        Point::new(x + side, y),
        Point::new(x + side, y + side),
        Point::new(x, y + side),
    ]
}

#[test]
fn a_point_beyond_the_limit_is_reported_and_stops_the_other_checks() {
    // Loading refuses such a point, so it comes from an edit to the place.
    let mut layers = valid();
    let beyond = COORD_LIMIT + 1;
    set_district(
        &mut layers,
        "town",
        vec![Point::new(0, 0), Point::new(beyond, 0), Point::new(0, 0)],
    );
    let findings = validate(&layers);
    assert_eq!(
        summary(&findings),
        [(COORDINATE_BEYOND_LIMIT, vec!["town"])]
    );
    assert_eq!(
        findings[0].numbers,
        BTreeMap::from([
            ("limit", i64::from(COORD_LIMIT)),
            ("x", i64::from(beyond)),
            ("y", 0)
        ])
    );
    assert_eq!(
        findings[0].message,
        format!(
            "The district `town` has a point at [{beyond}, 0], more than {COORD_LIMIT} dm from \
             the origin on an axis. Move it within the limit."
        )
    );

    // A street node beyond the limit is reported once, by the node, and its segments' lines are
    // not checked.
    let mut layers = valid();
    let nodes = &mut layers.streets.nodes;
    let b = nodes.handle("b").unwrap();
    let (frame, (_, gate)) = nodes.get(b).unwrap();
    nodes.set(b, (frame, (Point::new(40, -beyond), gate)));
    assert_eq!(
        summary(&validate(&layers)),
        [(COORDINATE_BEYOND_LIMIT, vec!["b"])]
    );
}

/// Revalidates after an edit and checks that the findings are those of a full validation.
fn revalidate(validation: &mut Validation, layers: &PhysicalLayers, changed: &[&str]) -> Vec<Id> {
    let changed: Vec<Id> = changed.iter().map(|text| id(text)).collect();
    let rechecked = validation.revalidate(layers, &changed);
    assert_eq!(validation.findings(), validate(layers));
    rechecked
}

#[test]
fn incremental_validation_matches_a_full_validation_after_each_edit() {
    let mut layers = valid();
    let mut validation = Validation::new(&layers);
    assert!(validation.findings().is_empty());

    // The ward runs clockwise. The far district is not rechecked.
    set_district(
        &mut layers,
        "ward",
        vec![Point::new(0, 0), Point::new(0, 500), Point::new(500, 500)],
    );
    let rechecked = revalidate(&mut validation, &layers, &["ward"]);
    assert!(rechecked.contains(&id("ward")));
    assert!(!rechecked.contains(&id("far")));
    assert_eq!(
        summary(&validation.findings()),
        [(RING_CLOCKWISE, vec!["ward"])]
    );

    // The ward is put right but out of the town, then the town moves off to the far district,
    // so the ward, which names the town, is rechecked though their boxes no longer meet.
    set_district(&mut layers, "ward", square(0, 0, 500));
    revalidate(&mut validation, &layers, &["ward"]);
    set_district(&mut layers, "town", square(80000, 80000, 20000));
    let rechecked = revalidate(&mut validation, &layers, &["town"]);
    assert!(rechecked.contains(&id("ward")));
    assert!(rechecked.contains(&id("far")));
    assert_eq!(
        summary(&validation.findings()),
        [(DISTRICT_NOT_WITHIN, vec!["ward", "town"])]
    );

    // A street node moves onto the other, so the stub between them has no length.
    let nodes = &mut layers.streets.nodes;
    let b = nodes.handle("b").unwrap();
    let (frame, (_, gate)) = nodes.get(b).unwrap();
    nodes.set(b, (frame, (Point::new(40, 0), gate)));
    let rechecked = revalidate(&mut validation, &layers, &["b"]);
    assert!(rechecked.contains(&id("stub")));
    assert_eq!(
        summary(&validation.findings()),
        [
            (DISTRICT_NOT_WITHIN, vec!["ward", "town"]),
            (LINE_ZERO_LENGTH, vec!["stub"]),
        ]
    );

    // The town is removed, and a district is added.
    layers.districts.remove_id("town").unwrap();
    let frame = Frame {
        status: Status::Canon,
        external: None,
    };
    let row = DistrictRow {
        within: None,
        ring: vec![Point::new(0, 0), Point::new(5, 0)],
    };
    layers.districts.insert(id("new"), (frame, row)).unwrap();
    revalidate(&mut validation, &layers, &["town", "new"]);
    assert_eq!(
        summary(&validation.findings()),
        [
            (RING_TOO_FEW_VERTICES, vec!["new"]),
            (LINE_ZERO_LENGTH, vec!["stub"]),
        ]
    );
}

#[test]
fn a_street_segment_whose_node_is_removed_is_still_a_subject() {
    let mut layers = valid();
    // The stub between the nodes has no length, so it has a finding to lose.
    let nodes = &mut layers.streets.nodes;
    let b = nodes.handle("b").unwrap();
    let (frame, (_, gate)) = nodes.get(b).unwrap();
    nodes.set(b, (frame, (Point::new(40, 0), gate)));
    let mut validation = Validation::new(&layers);
    assert_eq!(
        summary(&validation.findings()),
        [(LINE_ZERO_LENGTH, vec!["stub"])]
    );

    // Removing the node leaves the segments without a line. Neither a full validation nor an
    // incremental one panics or reports them; topology reports the missing node.
    layers.streets.nodes.remove_id("b").unwrap();
    let rechecked = revalidate(&mut validation, &layers, &["b"]);
    assert!(rechecked.contains(&id("stub")));
    assert!(rechecked.contains(&id("lane")));
    assert!(validation.findings().is_empty());

    // The segment's own vertices are still checked against the coordinate limit.
    let segments = &mut layers.streets.segments;
    let lane = segments.handle("lane").unwrap();
    let (frame, row) = segments.get(lane).unwrap();
    let via = vec![Point::new(0, COORD_LIMIT + 1)];
    segments.set(lane, (frame, StreetSegmentRow { via, ..row }));
    revalidate(&mut validation, &layers, &["lane"]);
    assert_eq!(
        summary(&validation.findings()),
        [(COORDINATE_BEYOND_LIMIT, vec!["lane"])]
    );
}

/// A sequence of pseudo-random numbers, for the edits of a test.
struct Sequence(u64);

impl Sequence {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }

    fn coordinate(&mut self) -> i32 {
        i32::try_from(self.below(5)).unwrap() * 1000
    }
}

#[test]
fn incremental_validation_matches_a_full_validation_over_random_edits() {
    // Nested districts whose rings are moved, reversed and collapsed at random.
    let mut text = String::new();
    for i in 0..8 {
        let within = if i == 0 {
            String::new()
        } else {
            format!("\"within\":\"d{}\",", i - 1)
        };
        text.push_str(&format!(
            "{{\"id\":\"d{i}\",\"status\":\"canon\",{within}\"ring\":[[0,0],[4000,0],[4000,4000]]}}\n"
        ));
    }
    let mut layers = with("authored/districts.jsonl", &text);
    let mut validation = Validation::new(&layers);
    let mut sequence = Sequence(7);
    let mut seen = BTreeSet::new();
    for _ in 0..300 {
        let district = format!("d{}", sequence.below(8));
        let count = sequence.below(5);
        let ring = (0..count)
            .map(|_| Point::new(sequence.coordinate(), sequence.coordinate()))
            .collect();
        set_district(&mut layers, &district, ring);
        revalidate(&mut validation, &layers, &[&district]);
        seen.extend(validation.findings().iter().map(|f| f.code));
    }
    // The edits reach every check that districts have.
    for code in [
        RING_TOO_FEW_VERTICES,
        RING_ZERO_LENGTH_EDGE,
        RING_SELF_INTERSECTION,
        RING_CLOCKWISE,
        DISTRICT_NOT_WITHIN,
    ] {
        assert!(seen.contains(code), "{code} was never found");
    }
}

#[test]
fn findings_are_ordered_by_layer_then_identifier() {
    let layers = with(
        "authored/structures.jsonl",
        concat!(
            "{\"id\":\"a-house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":600,\"footprint\":[[52,0],[60,5],[60,0]]}\n",
            "{\"id\":\"house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":600,\"footprint\":[[52,0],[60,5],[60,0]]}\n",
        ),
    );
    let mut layers = layers;
    set_district(&mut layers, "far", vec![]);
    assert_eq!(
        summary(&validate(&layers)),
        [
            (RING_TOO_FEW_VERTICES, vec!["far"]),
            (RING_CLOCKWISE, vec!["a-house"]),
            (RING_CLOCKWISE, vec!["house"]),
        ]
    );
}

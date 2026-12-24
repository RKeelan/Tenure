//! Tests of the validation framework and of tier 1, geometry. Tier 2 is tested in `topology/tests.rs`.

use std::collections::BTreeMap;

use super::geometry::*;
use super::*;
use crate::document::{FeatureTable, Frame, ParsedDocument, Status};
use crate::finding::Severity;
use crate::geom::{COORD_LIMIT, Point};
use crate::layers::districts::DistrictRow;
use crate::layers::gazetteer::Named;
use crate::layers::streets::StreetSegmentRow;
use crate::table::Columns;

/// The checks of tiers 1 and 2. The cities of their tests are a few metres across, which no city
/// is, so their tests leave plausibility out.
const EXACT_CHECKS: &[Check] = &[geometry::check, topology::check];

/// A validation of `layers` by the checks of tiers 1 and 2.
pub(super) fn exact(layers: &Layers, ruleset: Option<&Ruleset>) -> Validation {
    Validation::with_checks(layers, ruleset, EXACT_CHECKS)
}

/// The findings of tiers 1 and 2 of `layers`, without a ruleset.
fn validate(layers: &Layers) -> Vec<Finding> {
    exact(layers, None).findings()
}

/// A small city with no geometric faults, using every layer and every form of shape. The terrace
/// runs clockwise, which a terrace may.
pub(super) const VALID: [(&str, &str); 11] = [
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
            "{\"id\":\"brook\",\"status\":\"canon\",\"kind\":\"leat\",\"line\":[[0,0],[5,5],[5,5],[9,5]],\"width\":3}\n",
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
        "{\"id\":\"block\",\"status\":\"canon\",\"ring\":[[50,0],[70,0],[70,20]]}\n",
    ),
    (
        "authored/parcels.jsonl",
        "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[50,0],[70,0],[70,20]],\"points\":[{\"kind\":\"cesspit\",\"at\":[60,5]}]}\n",
    ),
    (
        "authored/structures.jsonl",
        "{\"id\":\"house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":600,\"footprint\":[[52,0],[60,0],[60,5]]}\n",
    ),
];

/// The files that empty the valid city of the features with ruleset keys to resolve.
pub(super) const NO_KEYS: [(&str, &str); 5] = [
    ("authored/fortifications.jsonl", ""),
    ("authored/street-segments.jsonl", ""),
    ("authored/structures.jsonl", ""),
    ("authored/water.jsonl", ""),
    (
        "authored/parcels.jsonl",
        "{\"id\":\"plot\",\"status\":\"canon\",\"city_block\":\"block\",\"ring\":[[50,0],[70,0],[70,20]]}\n",
    ),
];

/// The valid city with `file` replaced by `text`.
pub(super) fn with(file: &str, text: &str) -> Layers {
    with_files(&[(file, text)])
}

/// The valid city with each file of `replaced` replaced by its text.
pub(super) fn with_files(replaced: &[(&str, &str)]) -> Layers {
    let files: BTreeMap<String, Vec<u8>> = VALID
        .iter()
        .chain(replaced)
        .map(|(file, text)| ((*file).to_owned(), text.as_bytes().to_vec()))
        .collect();
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    Layers::load(&mut document).unwrap()
}

fn valid() -> Layers {
    with("authored/districts.jsonl", VALID[0].1)
}

pub(super) fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

/// Replaces the frame and row of the feature `id` of `table` with what `f` makes of them.
pub(super) fn edit<L, C: Columns + Clone>(
    table: &mut FeatureTable<L, C>,
    id: &str,
    f: impl FnOnce(&mut Frame, &mut C::Row),
) {
    let handle = table.handle(id).unwrap();
    let (mut frame, mut row) = table.get(handle).unwrap();
    f(&mut frame, &mut row);
    assert!(table.set(handle, (frame, row)));
}

/// The codes of the findings and the features each concerns.
pub(super) fn summary(findings: &[Finding]) -> Vec<(&'static str, Vec<&str>)> {
    findings
        .iter()
        .map(|f| (f.code, f.features.iter().map(Id::as_str).collect()))
        .collect()
}

/// The single finding of a city.
fn only(layers: &Layers) -> Finding {
    let findings = validate(layers);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    findings.into_iter().next().unwrap()
}

#[test]
fn a_valid_city_has_no_findings() {
    assert_eq!(validate(&valid()), Vec::new());
}

#[test]
fn the_fixture_city_has_no_findings_with_or_without_the_fixture_ruleset() {
    let layers = fixture_city();
    assert_eq!(super::validate(&layers, None), Vec::new());
    assert_eq!(
        super::validate(&layers, Some(&fixture_ruleset())),
        Vec::new()
    );
}

/// The fixture city of `tests/fixtures/city`.
pub(super) fn fixture_city() -> Layers {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/city");
    let mut document =
        ParsedDocument::read_dir(std::path::Path::new(root), &crate::layers::LAYERS).unwrap();
    Layers::load(&mut document).unwrap()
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
fn set_district(layers: &mut Layers, district: &str, ring: Vec<Point>) {
    let table = &mut layers.physical.districts;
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
    let nodes = &mut layers.physical.streets.nodes;
    let b = nodes.handle("b").unwrap();
    let (frame, (_, gate)) = nodes.get(b).unwrap();
    nodes.set(b, (frame, (Point::new(40, -beyond), gate)));
    assert_eq!(
        summary(&validate(&layers)),
        [(COORDINATE_BEYOND_LIMIT, vec!["b"])]
    );
}

/// Revalidates after an edit, without a ruleset, and checks the result as [`revalidate_with`]
/// does. Returns the identifiers of the features rechecked.
fn revalidate(validation: &mut Validation, layers: &Layers, changed: &[&str]) -> Vec<Id> {
    let change = Change::features(changed.iter().map(|text| id(text)));
    revalidate_with(validation, layers, None, &change)
        .rechecked
        .into_iter()
        .filter_map(|subject| subject.id().cloned())
        .collect()
}

/// Revalidates after an edit and checks that the findings are those of a full validation with
/// the same checks, and that the findings removed and added are the difference.
pub(super) fn revalidate_with(
    validation: &mut Validation,
    layers: &Layers,
    ruleset: Option<&Ruleset>,
    change: &Change,
) -> Revalidation {
    let before = validation.findings();
    let result = validation.revalidate(layers, ruleset, change);
    let after = validation.findings();
    assert_eq!(
        after,
        Validation::with_checks(layers, ruleset, validation.checks).findings()
    );
    let mut expected = difference(&before, &result.removed);
    assert_eq!(
        expected.len() + result.removed.len(),
        before.len(),
        "a removed finding was not there before"
    );
    expected.extend(result.added.iter().cloned());
    assert!(
        difference(&expected, &after).is_empty() && difference(&after, &expected).is_empty(),
        "the findings removed and added are not the difference"
    );
    result
}

#[test]
fn incremental_validation_matches_a_full_validation_after_each_edit() {
    let mut layers = valid();
    let mut validation = exact(&layers, None);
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
    let nodes = &mut layers.physical.streets.nodes;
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
    layers.physical.districts.remove_id("town").unwrap();
    let frame = Frame {
        status: Status::Canon,
        external: None,
    };
    let row = DistrictRow {
        within: None,
        ring: vec![Point::new(0, 0), Point::new(5, 0)],
    };
    layers
        .physical
        .districts
        .insert(id("new"), (frame, row))
        .unwrap();
    revalidate(&mut validation, &layers, &["town", "new"]);
    assert_eq!(
        summary(&validation.findings()),
        [
            (RING_TOO_FEW_VERTICES, vec!["new"]),
            (topology::DANGLING_REFERENCE, vec!["ward"]),
            (LINE_ZERO_LENGTH, vec!["stub"]),
        ]
    );
}

#[test]
fn a_street_segment_whose_node_is_removed_is_still_a_subject() {
    let mut layers = valid();
    // The stub between the nodes has no length, so it has a finding to lose.
    let nodes = &mut layers.physical.streets.nodes;
    let b = nodes.handle("b").unwrap();
    let (frame, (_, gate)) = nodes.get(b).unwrap();
    nodes.set(b, (frame, (Point::new(40, 0), gate)));
    let mut validation = exact(&layers, None);
    assert_eq!(
        summary(&validation.findings()),
        [(LINE_ZERO_LENGTH, vec!["stub"])]
    );

    // Removing the node leaves the segments without a line. Neither a full validation nor an
    // incremental one panics or checks their lines; topology reports the missing node.
    layers.physical.streets.nodes.remove_id("b").unwrap();
    let rechecked = revalidate(&mut validation, &layers, &["b"]);
    assert!(rechecked.contains(&id("stub")));
    assert!(rechecked.contains(&id("lane")));
    let dangling = topology::DANGLING_REFERENCE;
    assert_eq!(
        summary(&validation.findings()),
        [(dangling, vec!["lane"]), (dangling, vec!["stub"])]
    );

    // The segment's own vertices are still checked against the coordinate limit.
    let segments = &mut layers.physical.streets.segments;
    let lane = segments.handle("lane").unwrap();
    let (frame, row) = segments.get(lane).unwrap();
    let via = vec![Point::new(0, COORD_LIMIT + 1)];
    segments.set(lane, (frame, StreetSegmentRow { via, ..row }));
    revalidate(&mut validation, &layers, &["lane"]);
    assert_eq!(
        summary(&validation.findings()),
        [
            (COORDINATE_BEYOND_LIMIT, vec!["lane"]),
            (dangling, vec!["lane"]),
            (dangling, vec!["stub"])
        ]
    );
}

/// A sequence of pseudo-random numbers, for the edits of a test.
pub(super) struct Sequence(pub(super) u64);

impl Sequence {
    pub(super) fn below(&mut self, n: u64) -> u64 {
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
    let mut validation = exact(&layers, None);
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

// Checks for the tests of the framework, which read what no check of the tiers reads yet: through
// chains of references, the neighbours the spatial index gives, the features that name the
// subject, the ruleset, and the city as a whole.

/// For a structure, where the `to` node of each entrance's street segment is, read through the
/// segment.
fn entrance_nodes(context: &mut Context<'_>) -> Vec<Finding> {
    let Some(FeatureHandle::Beneath(Named::Structure(handle))) = context.handle() else {
        return Vec::new();
    };
    let physical = &context.layers().physical;
    let (_, row) = physical.structures.get(handle).unwrap();
    let mut findings = Vec::new();
    for entrance in row.entrances {
        let Some((_, segment)) = context.get(&physical.streets.segments, entrance.along) else {
            continue;
        };
        if let Some((_, (to, _))) = context.get(&physical.streets.nodes, segment.to) {
            findings.push(
                test_finding(context, "test-entrance")
                    .with("x", to.x)
                    .with("y", to.y),
            );
        }
    }
    findings
}

/// For a structure, how many features' boxes meet its own.
fn neighbour_count(context: &mut Context<'_>) -> Vec<Finding> {
    if !matches!(
        context.handle(),
        Some(FeatureHandle::Beneath(Named::Structure(_)))
    ) {
        return Vec::new();
    }
    let neighbours = context.neighbours();
    vec![test_finding(context, "test-neighbours").with("count", count_of(neighbours.len()))]
}

/// For a household, how many features name it.
fn referrer_count(context: &mut Context<'_>) -> Vec<Finding> {
    if !matches!(
        context.handle(),
        Some(FeatureHandle::Beneath(Named::Household(_)))
    ) {
        return Vec::new();
    }
    let referrers = context.referrers();
    vec![test_finding(context, "test-referrers").with("count", count_of(referrers.len()))]
}

/// For a district, whether there is a ruleset.
fn ruleset_given(context: &mut Context<'_>) -> Vec<Finding> {
    if !matches!(
        context.handle(),
        Some(FeatureHandle::Beneath(Named::District(_)))
    ) {
        return Vec::new();
    }
    let code = match context.ruleset() {
        Some(_) => "test-ruleset",
        None => "test-no-ruleset",
    };
    vec![test_finding(context, code)]
}

/// For the city, how many districts it has.
fn district_count(context: &mut Context<'_>) -> Vec<Finding> {
    if context.subject() != &Subject::City {
        return Vec::new();
    }
    let districts = context.layers().physical.districts.len();
    vec![test_finding(context, "test-districts").with("count", count_of(districts))]
}

/// The tier 1 checks and the checks for the tests of the framework.
const TEST_CHECKS: &[Check] = &[
    geometry::check,
    entrance_nodes,
    neighbour_count,
    referrer_count,
    ruleset_given,
    district_count,
];

/// A warning with code `code` about the subject of `context`.
fn test_finding(context: &Context<'_>, code: &'static str) -> Finding {
    let features = context.id().into_iter().cloned().collect();
    Finding::new(Severity::Warning, code, features, "A finding of a test.")
}

fn count_of(n: usize) -> i64 {
    i64::try_from(n).unwrap()
}

/// The house, with an entrance on `lane`, and a structure away from the streets.
const HOUSES: &str = concat!(
    "{\"id\":\"far-house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":600,\"footprint\":[[200,200],[210,200],[210,205]]}\n",
    "{\"id\":\"house\",\"status\":\"canon\",\"parcel\":\"plot\",\"kind\":\"house\",\"height\":600,\"entrances\":[{\"along\":\"lane\",\"side\":\"left\",\"offset\":10}],\"footprint\":[[52,0],[60,0],[60,5]]}\n",
);

/// Two households, one with a member.
const HOUSEHOLDS: [(&str, &str); 2] = [
    (
        "authored/households.jsonl",
        concat!(
            "{\"id\":\"smiths\",\"status\":\"canon\",\"size\":3}\n",
            "{\"id\":\"tanners\",\"status\":\"canon\"}\n",
        ),
    ),
    (
        "authored/persons.jsonl",
        "{\"id\":\"ann\",\"status\":\"canon\",\"household\":\"smiths\",\"sex\":\"female\"}\n",
    ),
];

/// Moves street node `node` to `at`.
fn move_node(layers: &mut Layers, node: &str, at: Point) {
    let nodes = &mut layers.physical.streets.nodes;
    let handle = nodes.handle(node).unwrap();
    let (frame, (_, gate)) = nodes.get(handle).unwrap();
    assert!(nodes.set(handle, (frame, (at, gate))));
}

/// The findings with code `code`, by the identifier of their first feature, with their numbers.
fn numbers_of(findings: &[Finding], code: &str) -> Vec<(String, Vec<i64>)> {
    findings
        .iter()
        .filter(|f| f.code == code)
        .map(|f| {
            let feature = f.features.first().map(Id::to_string).unwrap_or_default();
            (feature, f.numbers.values().copied().collect())
        })
        .collect()
}

#[test]
fn a_check_is_rechecked_when_a_feature_at_the_end_of_a_chain_it_read_changes() {
    let mut layers = with("authored/structures.jsonl", HOUSES);
    let mut validation = Validation::with_checks(&layers, None, TEST_CHECKS);
    assert_eq!(
        numbers_of(&validation.findings(), "test-entrance"),
        [("house".to_owned(), vec![40, 100])]
    );
    // The house reads lane, which reads b. Only b changes.
    move_node(&mut layers, "b", Point::new(400, 400));
    let rechecked = revalidate(&mut validation, &layers, &["b"]);
    assert!(rechecked.contains(&id("house")));
    assert_eq!(
        numbers_of(&validation.findings(), "test-entrance"),
        [("house".to_owned(), vec![400, 400])]
    );
}

#[test]
fn a_check_is_rechecked_when_a_box_that_did_not_change_by_edit_comes_to_meet_its_own() {
    let mut layers = with("authored/structures.jsonl", HOUSES);
    let mut validation = Validation::with_checks(&layers, None, TEST_CHECKS);
    let far = |validation: &Validation| {
        numbers_of(&validation.findings(), "test-neighbours")
            .into_iter()
            .find(|(feature, _)| feature == "far-house")
            .unwrap()
            .1
    };
    // The far house meets the town and the ward.
    assert_eq!(far(&validation), [2]);
    // Moving b stretches the boxes of both segments over the far house, though b's own box
    // does not meet it.
    move_node(&mut layers, "b", Point::new(400, 400));
    let rechecked = revalidate(&mut validation, &layers, &["b"]);
    assert!(rechecked.contains(&id("far-house")));
    assert_eq!(far(&validation), [4]);
}

#[test]
fn a_feature_is_rechecked_when_a_feature_that_names_it_changes() {
    let mut layers = with_files(&HOUSEHOLDS);
    let mut validation = Validation::with_checks(&layers, None, TEST_CHECKS);
    let counts = |validation: &Validation| numbers_of(&validation.findings(), "test-referrers");
    assert_eq!(
        counts(&validation),
        [
            ("smiths".to_owned(), vec![1]),
            ("tanners".to_owned(), vec![0])
        ]
    );

    // Ann moves to the tanners: both households are rechecked, though neither changed.
    let persons = &mut layers.actors.persons;
    let ann = persons.handle("ann").unwrap();
    let (frame, row) = persons.get(ann).unwrap();
    let tanners = layers.actors.households.handle("tanners").unwrap();
    let moved = crate::layers::actors::PersonRow {
        household: tanners,
        ..row.clone()
    };
    persons.set(ann, (frame.clone(), moved));
    let rechecked = revalidate(&mut validation, &layers, &["ann"]);
    assert!(rechecked.contains(&id("smiths")));
    assert!(rechecked.contains(&id("tanners")));
    assert_eq!(
        counts(&validation),
        [
            ("smiths".to_owned(), vec![0]),
            ("tanners".to_owned(), vec![1])
        ]
    );

    // Bob joins the smiths, and Ann is removed.
    let smiths = layers.actors.households.handle("smiths").unwrap();
    let bob = crate::layers::actors::PersonRow {
        household: smiths,
        ..row
    };
    layers
        .actors
        .persons
        .insert(id("bob"), (frame, bob))
        .unwrap();
    layers.actors.persons.remove_id("ann").unwrap();
    revalidate(&mut validation, &layers, &["bob", "ann"]);
    assert_eq!(
        counts(&validation),
        [
            ("smiths".to_owned(), vec![1]),
            ("tanners".to_owned(), vec![0])
        ]
    );
}

#[test]
fn the_city_is_a_subject_listed_last_and_checked_after_every_edit() {
    let mut layers = valid();
    let mut validation = Validation::with_checks(&layers, None, TEST_CHECKS);
    let findings = validation.findings();
    let last = findings.last().unwrap();
    assert_eq!(last.code, "test-districts");
    assert!(last.features.is_empty());
    assert_eq!(last.numbers, BTreeMap::from([("count", 3)]));

    layers.physical.districts.remove_id("far").unwrap();
    let result = revalidate_with(
        &mut validation,
        &layers,
        None,
        &Change::features([id("far")]),
    );
    assert!(result.rechecked.contains(&Subject::City));
    assert_eq!(
        validation.findings().last().unwrap().numbers,
        BTreeMap::from([("count", 2)])
    );
}

pub(super) fn fixture_ruleset() -> Ruleset {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/ruleset");
    Ruleset::read_dir(std::path::Path::new(root)).unwrap()
}

#[test]
fn a_change_of_ruleset_rechecks_the_checks_that_read_it() {
    // Every street segment, fortification and structure has a kind to resolve, so the city has
    // none.
    let layers = with_files(&NO_KEYS);
    assert!(!Validation::new(&layers, None).reads_ruleset());
    let mut validation = Validation::with_checks(&layers, None, TEST_CHECKS);
    assert!(validation.reads_ruleset());
    assert_eq!(
        numbers_of(&validation.findings(), "test-no-ruleset").len(),
        3
    );

    let ruleset = fixture_ruleset();
    let change = Change {
        features: Vec::new(),
        ruleset: true,
    };
    let result = revalidate_with(&mut validation, &layers, Some(&ruleset), &change);
    assert_eq!(result.removed.len(), 3);
    assert_eq!(summary(&result.added).len(), 3);
    assert!(result.rechecked.contains(&Subject::Feature {
        layer: 0,
        id: id("ward")
    }));
    // A parcel reads no ruleset, and is not rechecked.
    assert!(!result.rechecked.contains(&Subject::Feature {
        layer: 9,
        id: id("plot")
    }));
    assert_eq!(numbers_of(&validation.findings(), "test-ruleset").len(), 3);
}

#[test]
fn revalidation_returns_the_findings_it_removed_and_added() {
    let mut layers = valid();
    let mut validation = exact(&layers, None);
    let change = Change::features([id("ward")]);
    set_district(
        &mut layers,
        "ward",
        vec![Point::new(0, 0), Point::new(0, 500), Point::new(500, 500)],
    );
    let result = revalidate_with(&mut validation, &layers, None, &change);
    assert_eq!(summary(&result.added), [(RING_CLOCKWISE, vec!["ward"])]);
    assert!(result.removed.is_empty());

    // Moving the ward elsewhere, still clockwise, keeps its finding, which is in neither list.
    set_district(
        &mut layers,
        "ward",
        vec![
            Point::new(10, 10),
            Point::new(10, 500),
            Point::new(500, 500),
        ],
    );
    let result = revalidate_with(&mut validation, &layers, None, &change);
    assert!(result.added.is_empty() && result.removed.is_empty());

    set_district(&mut layers, "ward", square(0, 0, 500));
    let result = revalidate_with(&mut validation, &layers, None, &change);
    assert_eq!(summary(&result.removed), [(RING_CLOCKWISE, vec!["ward"])]);
    assert!(result.added.is_empty());
}

#[test]
fn a_street_segment_whose_node_is_removed_is_boxed_by_its_via_points() {
    let mut layers = valid();
    let mut validation = exact(&layers, None);
    layers.physical.streets.nodes.remove_id("b").unwrap();
    revalidate(&mut validation, &layers, &["b"]);
    let bounds = |segment: &str| {
        validation.entries[&Subject::Feature {
            layer: 7,
            id: id(segment),
        }]
            .bounds
    };
    // The lane's via point is [45, 50], and its width 30.
    assert_eq!(
        bounds("lane"),
        Some(Rect::new(Point::new(30, 35), Point::new(60, 65)))
    );
    assert_eq!(bounds("stub"), None);
}

#[test]
fn every_feature_of_every_layer_is_a_subject_in_layer_order() {
    let layers = with_files(&[
        HOUSEHOLDS[0],
        HOUSEHOLDS[1],
        (
            "authored/names.jsonl",
            "{\"id\":\"smith-family\",\"status\":\"canon\",\"name\":\"Smith\",\"of\":[\"smiths\"]}\n",
        ),
        (
            "authored/finishes.jsonl",
            "{\"id\":\"finish-white\",\"status\":\"canon\",\"finish\":\"white\",\"factor\":40}\n",
        ),
    ]);
    let validation = Validation::with_checks(&layers, None, TEST_CHECKS);
    let subjects: Vec<&Subject> = validation.entries.keys().collect();
    assert!(subjects.is_sorted());
    assert_eq!(subjects.last(), Some(&&Subject::City));
    let layer_of = |name: &str| {
        subjects
            .iter()
            .find(|subject| subject.id().is_some_and(|id| id.as_str() == name))
            .map(|subject| match subject {
                Subject::Feature { layer, .. } => LAYERS[*layer].name,
                Subject::City => unreachable!(),
            })
    };
    assert_eq!(layer_of("smiths"), Some("households"));
    assert_eq!(layer_of("ann"), Some("persons"));
    assert_eq!(layer_of("smith-family"), Some("names"));
    assert_eq!(layer_of("finish-white"), Some("finishes"));
    // The gazetteer's entry names the smiths too.
    assert_eq!(
        numbers_of(&validation.findings(), "test-referrers")[0],
        ("smiths".to_owned(), vec![2])
    );
}

#[test]
fn incremental_validation_matches_a_full_validation_over_random_edits_to_chains_and_references() {
    let mut layers = with_files(&[
        ("authored/structures.jsonl", HOUSES),
        HOUSEHOLDS[0],
        HOUSEHOLDS[1],
        (
            "authored/street-nodes.jsonl",
            concat!(
                "{\"id\":\"a\",\"status\":\"canon\",\"at\":[40,0]}\n",
                "{\"id\":\"b\",\"status\":\"canon\",\"at\":[40,100]}\n",
                "{\"id\":\"c\",\"status\":\"canon\",\"at\":[300,300]}\n",
            ),
        ),
    ]);
    let ruleset = fixture_ruleset();
    let mut given = false;
    let mut validation = Validation::with_checks(&layers, None, TEST_CHECKS);
    let mut sequence = Sequence(11);
    let mut seen = BTreeSet::new();
    let nodes = ["a", "b", "c"];
    let segments = ["lane", "stub"];
    let structures = ["far-house", "house"];
    let households = ["smiths", "tanners"];
    let persons = ["ann", "bob", "cy"];
    let pick = |sequence: &mut Sequence, from: &[&'static str]| {
        from[usize::try_from(sequence.below(from.len() as u64)).unwrap()]
    };
    let point = |sequence: &mut Sequence| {
        let scale = |n: u64| i32::try_from(n).unwrap() * 100;
        Point::new(scale(sequence.below(5)), scale(sequence.below(5)))
    };
    let frame = Frame {
        status: Status::Canon,
        external: None,
    };
    for _ in 0..400 {
        let mut change = Change::default();
        match sequence.below(8) {
            // A node moves, or is removed, or is put back.
            0 => {
                let node = pick(&mut sequence, &nodes);
                let table = &mut layers.physical.streets.nodes;
                if sequence.below(4) == 0 && table.handle(node).is_some() {
                    table.remove_id(node);
                } else if table.handle(node).is_some() {
                    move_node(&mut layers, node, point(&mut sequence));
                } else {
                    let at = point(&mut sequence);
                    table.insert(id(node), (frame.clone(), (at, None))).unwrap();
                }
                change.features.push(id(node));
            }
            // A segment is joined to other nodes, or given other via points.
            1 => {
                let segment = pick(&mut sequence, &segments);
                let from = pick(&mut sequence, &nodes);
                let to = pick(&mut sequence, &nodes);
                let via: Vec<Point> = (0..sequence.below(3))
                    .map(|_| point(&mut sequence))
                    .collect();
                let streets = &mut layers.physical.streets;
                let (Some(from), Some(to)) = (streets.nodes.handle(from), streets.nodes.handle(to))
                else {
                    continue;
                };
                let handle = streets.segments.handle(segment).unwrap();
                let (frame, row) = streets.segments.get(handle).unwrap();
                let row = StreetSegmentRow {
                    from,
                    to,
                    via,
                    ..row
                };
                streets.segments.set(handle, (frame, row));
                change.features.push(id(segment));
            }
            // A structure's entrance moves to another segment, or it loses its entrances.
            2 => {
                let structure = pick(&mut sequence, &structures);
                let segment = pick(&mut sequence, &segments);
                let physical = &mut layers.physical;
                let along = physical.streets.segments.handle(segment).unwrap();
                let handle = physical.structures.handle(structure).unwrap();
                let (frame, mut row) = physical.structures.get(handle).unwrap();
                row.entrances = if sequence.below(3) == 0 {
                    Vec::new()
                } else {
                    vec![crate::layers::position::Position {
                        along,
                        side: crate::layers::position::Side::Left,
                        offset: 0,
                    }]
                };
                physical.structures.set(handle, (frame, row));
                change.features.push(id(structure));
            }
            // A person joins a household, moves to another, or is removed.
            3 => {
                let person = pick(&mut sequence, &persons);
                let household = pick(&mut sequence, &households);
                let household = layers.actors.households.handle(household).unwrap();
                let table = &mut layers.actors.persons;
                match table.handle(person) {
                    Some(handle) if sequence.below(3) == 0 => {
                        table.remove(handle);
                    }
                    Some(handle) => {
                        let (frame, mut row) = table.get(handle).unwrap();
                        row.household = household;
                        table.set(handle, (frame, row));
                    }
                    None => {
                        let row = crate::layers::actors::PersonRow {
                            household,
                            head: false,
                            relation: None,
                            sex: crate::layers::actors::Sex::Male,
                            born: None,
                            statuses: Vec::new(),
                            occupation: None,
                        };
                        table.insert(id(person), (frame.clone(), row)).unwrap();
                    }
                }
                change.features.push(id(person));
            }
            // A district moves.
            4 => {
                let district = pick(&mut sequence, &["town", "ward"]);
                let corner = point(&mut sequence);
                let side = i32::try_from(sequence.below(4)).unwrap() * 100;
                set_district(&mut layers, district, square(corner.x, corner.y, side));
                change.features.push(id(district));
            }
            // A district is removed or put back.
            5 => {
                let table = &mut layers.physical.districts;
                if table.remove_id("far").is_none() {
                    let row = DistrictRow {
                        within: None,
                        ring: square(0, 0, 100),
                    };
                    table.insert(id("far"), (frame.clone(), row)).unwrap();
                }
                change.features.push(id("far"));
            }
            // A district is given the identifier of a structure, or loses it again.
            6 => {
                let table = &mut layers.physical.districts;
                if table.remove_id("house").is_none() {
                    let corner = point(&mut sequence);
                    let row = DistrictRow {
                        within: None,
                        ring: square(corner.x, corner.y, 100),
                    };
                    table.insert(id("house"), (frame.clone(), row)).unwrap();
                }
                change.features.push(id("house"));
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
        "test-entrance",
        "test-neighbours",
        "test-referrers",
        "test-ruleset",
        "test-no-ruleset",
        "test-districts",
        LINE_ZERO_LENGTH,
        DISTRICT_NOT_WITHIN,
    ] {
        assert!(seen.contains(code), "{code} was never found");
    }
}

#[test]
fn features_of_two_layers_with_one_identifier_are_both_subjects() {
    // Loading refuses an identifier used twice, but an edit can make one: here a district
    // `house` beside the structure `house`.
    let mut layers = with("authored/structures.jsonl", HOUSES);
    let mut validation = Validation::with_checks(&layers, None, TEST_CHECKS);
    let row = DistrictRow {
        within: None,
        ring: vec![Point::new(0, 0), Point::new(5, 0)],
    };
    let frame = Frame {
        status: Status::Canon,
        external: None,
    };
    layers
        .physical
        .districts
        .insert(id("house"), (frame, row))
        .unwrap();
    let result = revalidate_with(
        &mut validation,
        &layers,
        None,
        &Change::features([id("house")]),
    );
    let district = Subject::Feature {
        layer: 0,
        id: id("house"),
    };
    let structure = Subject::Feature {
        layer: 10,
        id: id("house"),
    };
    assert!(result.rechecked.contains(&district));
    assert!(result.rechecked.contains(&structure));
    // The district has its findings, and the city counts it, while the structure keeps its own.
    assert_eq!(
        summary(&result.added),
        [
            (RING_TOO_FEW_VERTICES, vec!["house"]),
            ("test-no-ruleset", vec!["house"]),
            ("test-districts", vec![]),
        ]
    );
    assert_eq!(
        numbers_of(&validation.findings(), "test-entrance"),
        [("house".to_owned(), vec![40, 100])]
    );

    // Removing the district leaves the structure.
    layers.physical.districts.remove_id("house").unwrap();
    revalidate_with(
        &mut validation,
        &layers,
        None,
        &Change::features([id("house")]),
    );
    assert!(!validation.entries.contains_key(&district));
    assert!(validation.entries.contains_key(&structure));
}

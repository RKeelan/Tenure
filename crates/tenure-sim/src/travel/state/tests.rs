//! Tests of what a run holds of travel.

use std::collections::VecDeque;

use serde_json::{Value, json};
use tenure_core::document::ParsedDocument;
use tenure_core::layers::LAYERS;
use tenure_core::random::Seed;

use super::*;
use crate::command::{Command, Outcome};
use crate::fixtures::{empty_run, town_run};
use crate::snapshot::place_files;
use crate::step::{Observer, System};
use crate::travel::{Alone, FacilityFeature, Site, TravelHost};

/// The days on which travel tables were made, with the rows that were counted.
#[derive(Default)]
struct Made(Vec<u64>);

impl Observer for Made {
    fn begin(&mut self, _: System) {}

    fn end(&mut self, system: System, rows: u64) {
        if system == System::Travel {
            self.0.push(rows);
        }
    }
}

/// A host that returns the results it was given beforehand.
struct Given(VecDeque<TravelMade>);

impl TravelHost for Given {
    fn rebuild(&mut self, _: TravelJob) -> TravelMade {
        self.0.pop_front().expect("a result for each job")
    }
}

fn queue(run: &mut Run, edits: Value) {
    let command: Command =
        serde_json::from_value(json!({ "command": "edit-streets", "edits": edits })).unwrap();
    run.queue(command).unwrap();
}

/// Applies a command that is carried out.
pub(in crate::travel) fn carry_out(run: &mut Run, edits: Value) {
    let mut outcomes: Vec<Outcome> = Vec::new();
    queue(run, edits);
    run.apply_queued(&mut outcomes);
    assert_eq!(outcomes[0].refusal, None);
}

pub(in crate::travel) fn step(run: &mut Run) {
    run.step(&mut (), &mut ());
}

/// An edit to the street between two nodes, with the given fields besides its usual ones.
fn street(edit: &str, id: &str, [from, to]: [&str; 2], fields: Value) -> Value {
    let mut record = json!({ "from": from, "to": to, "kind": "road", "width": 80 });
    let Value::Object(fields) = fields else {
        panic!("the fields are an object");
    };
    record.as_object_mut().unwrap().extend(fields);
    json!({ "edit": edit, "id": id, "status": "canon", "record": record })
}

/// A change to the north part of the high street of the town.
fn high_street(fields: Value) -> Value {
    let ends = ["market-cross", "high-street-n"];
    street("change-street-segment", "high-street-2", ends, fields)
}

/// A path between the ends of two streets of the town, which carts cannot use.
pub(in crate::travel) fn path() -> Value {
    let ends = ["back-lane-w", "high-street-s"];
    let kind = json!({ "kind": "footpath" });
    street("add-street-segment", "short-cut", ends, kind)
}

fn node(edit: &str, id: &str, [x, y]: [i32; 2], gate: Option<&str>) -> Value {
    let mut record = json!({ "at": [x, y] });
    if let Some(gate) = gate {
        record["gate"] = json!(gate);
    }
    json!({ "edit": edit, "id": id, "status": "canon", "record": record })
}

pub(in crate::travel) fn reloaded(run: &Run) -> Run {
    let file = run.save(Vec::new(), "1").unwrap();
    Run::load(&file[..], u64::MAX).unwrap()
}

#[test]
fn tables_are_made_on_the_first_day_and_after_an_edit() {
    let mut run = town_run();
    assert!(run.travel().is_none());
    assert!(run.travel_job().is_none());
    let mut made = Made::default();
    for day in 0..6 {
        if day == 3 {
            // Two commands that come to nothing together, and one more.
            let first = json!([path()]);
            let removed = json!([{ "edit": "remove-street-segment", "id": "short-cut" }]);
            for edits in [first.clone(), removed, first] {
                queue(&mut run, edits);
            }
        }
        run.step(&mut made, &mut ());
        assert!(run.travel().is_some());
        assert_eq!(made.0.len(), if day < 3 { 1 } else { 2 }, "day {day}");
    }
    // The rows are the segments.
    assert_eq!(made.0, [3, 4]);
    // The path is not for carts, so the city has a cart network now.
    assert!(run.travel().unwrap().groupings().cart.is_some());
}

#[test]
fn a_city_without_streets_has_tables() {
    let mut run = empty_run();
    step(&mut run);
    assert!(run.travel().unwrap().foot().network().nodes().is_empty());
    assert_eq!(reloaded(&run).digest(), run.digest());
}

#[test]
fn a_run_that_starts_empty_keeps_small_cells_as_it_grows() {
    // A grid of streets 50 m apart, built in two parts.
    const SIDE: i32 = 24;
    let name = |x: i32, y: i32| format!("n-{y}-{x}");
    let rows = |corner: i32, rows: std::ops::Range<i32>| {
        let places: Vec<_> = rows.flat_map(|y| (0..SIDE).map(move |x| (x, y))).collect();
        let nodes = places.iter().map(|&(x, y)| {
            let at = [corner + 500 * x, corner + 500 * y];
            node("add-street-node", &name(x, y), at, None)
        });
        let beside = places.iter().flat_map(|&(x, y)| {
            let west = (x > 0).then(|| (format!("e-{y}-{x}"), name(x - 1, y), name(x, y)));
            let south = (y > 0).then(|| (format!("s-{y}-{x}"), name(x, y - 1), name(x, y)));
            west.into_iter().chain(south)
        });
        let streets =
            beside.map(|(id, from, to)| street("add-street-segment", &id, [&from, &to], json!({})));
        Value::Array(nodes.chain(streets).collect())
    };
    // From the middle of the plane, and beyond it.
    for corner in [0, 42_500] {
        let mut run = empty_run();
        step(&mut run);
        carry_out(&mut run, rows(corner, 0..12));
        step(&mut run);
        let foot = |run: &Run| run.travel().unwrap().groupings().foot.unwrap();
        assert_eq!(foot(&run), Grouping::Nodes);
        carry_out(&mut run, rows(corner, 12..SIDE));
        step(&mut run);
        assert!(matches!(foot(&run), Grouping::Cells(8..=100)));
        let mut loaded = reloaded(&run);
        step(&mut run);
        step(&mut loaded);
        assert_eq!(loaded.digest(), run.digest());
    }
}

#[test]
fn only_edits_that_change_travel_call_for_tables() {
    let lonely = |edit, x| node(edit, "lonely", [x, 1100], None);
    let mut with_status = high_street(json!({ "rank": "main" }));
    with_status["status"] = json!("placeholder");
    with_status["external"] = json!("survey");
    let turned = ["high-street-n", "market-cross"];
    let turned = street("change-street-segment", "high-street-2", turned, json!({}));
    let cases = [
        (json!([]), false),
        (json!([lonely("add-street-node", 1700)]), false),
        (
            json!([
                lonely("add-street-node", 1700),
                lonely("change-street-node", 1800)
            ]),
            false,
        ),
        (json!([with_status]), false),
        (json!([high_street(json!({ "width": 70 }))]), false),
        (json!([high_street(json!({ "rank": "lane" }))]), false),
        (json!([high_street(json!({ "kind": "footpath" }))]), true),
        (json!([high_street(json!({ "works": ["paving"] }))]), true),
        (json!([high_street(json!({ "via": [[1010, 1500]] }))]), true),
        (json!([turned]), true),
        (json!([path()]), true),
        (
            json!([node("change-street-node", "back-lane-w", [390, 1100], None)]),
            true,
        ),
        (
            json!([node(
                "change-street-node",
                "back-lane-w",
                [400, 1100],
                Some("north-gate")
            )]),
            true,
        ),
        (
            json!([node("change-street-node", "back-lane-w", [400, 1100], None)]),
            false,
        ),
    ];
    for (edits, changes) in cases {
        let mut run = town_run();
        step(&mut run);
        carry_out(&mut run, edits.clone());
        assert_eq!(run.travel.needs_tables(), changes, "{edits}");
    }
}

/// The tables refer to the street that is gone, though the new one is like it.
#[test]
fn a_street_that_is_removed_and_added_again_calls_for_tables() {
    let mut run = town_run();
    carry_out(&mut run, json!([path()]));
    step(&mut run);
    let removed = json!({ "edit": "remove-street-segment", "id": "short-cut" });
    carry_out(&mut run, json!([removed, path()]));
    assert!(run.travel.needs_tables());
}

#[test]
fn the_works_of_a_street_in_another_order_change_nothing() {
    let mut run = town_run();
    let works = |works: [&str; 2]| json!([high_street(json!({ "works": works }))]);
    carry_out(&mut run, works(["paving", "bridge"]));
    step(&mut run);
    carry_out(&mut run, works(["bridge", "paving"]));
    assert!(!run.travel.needs_tables());
}

#[test]
fn tables_made_early_for_a_loaded_run_are_those_that_its_step_makes() {
    let mut run = town_run();
    carry_out(&mut run, json!([path()]));
    step(&mut run);
    assert!(run.travel_job().is_none());
    let (mut early, mut late) = (reloaded(&run), reloaded(&run));
    assert!(early.travel().is_none());
    let made = early.travel_job().unwrap().run(&Alone);
    early.take_travel(made);
    assert!(early.travel_job().is_none());
    assert_eq!(early.digest(), run.digest());
    let (mut made_early, mut made_late) = (Made::default(), Made::default());
    early.step(&mut made_early, &mut ());
    late.step(&mut made_late, &mut ());
    step(&mut run);
    assert_eq!((made_early.0.len(), made_late.0.len()), (0, 1));
    let tables = |run: &Run| format!("{:?} {:?}", run.travel(), run.facility_access());
    assert_eq!(tables(&early), tables(&late));
    for loaded in [&early, &late] {
        assert_eq!(loaded.digest(), run.digest());
        assert!(loaded.save(Vec::new(), "1").unwrap() == run.save(Vec::new(), "1").unwrap());
    }
}

#[test]
fn a_run_saved_with_an_edit_to_come_waits_for_its_step() {
    let mut run = town_run();
    step(&mut run);
    carry_out(&mut run, json!([path()]));
    let mut loaded = reloaded(&run);
    assert!(loaded.travel_job().is_none());
    assert_eq!(loaded.digest(), run.digest());
    for run in [&mut run, &mut loaded] {
        assert!(run.travel.needs_tables());
        step(run);
    }
    assert_eq!(loaded.digest(), run.digest());
    let groupings = |run: &Run| run.travel().unwrap().groupings();
    assert_eq!(groupings(&loaded), groupings(&run));
}

#[test]
fn early_tables_that_come_late_serve_until_the_next_step() {
    let mut run = town_run();
    step(&mut run);
    let mut loaded = reloaded(&run);
    let [first, second] = [(); 2].map(|()| loaded.travel_job().unwrap().run(&Alone));
    carry_out(&mut loaded, json!([path()]));
    assert!(loaded.travel_job().is_none());
    let digest = loaded.digest();
    loaded.take_travel(first);
    assert_eq!(loaded.digest(), digest);
    assert!(loaded.travel().unwrap().groupings().cart.is_none());
    step(&mut loaded);
    // These are passed over.
    loaded.take_travel(second);
    assert!(loaded.travel().unwrap().groupings().cart.is_some());
}

#[test]
#[should_panic(expected = "those of this run")]
fn early_tables_of_another_run_are_a_fault() {
    let mut run = town_run();
    step(&mut run);
    let made = reloaded(&run).travel_job().unwrap().run(&Alone);
    reloaded(&run).take_travel(made);
}

#[test]
#[should_panic(expected = "the result of the job that it was given")]
fn the_tables_of_an_earlier_job_are_a_fault() {
    let mut run = town_run();
    step(&mut run);
    let mut loaded = reloaded(&run);
    let made = loaded.travel_job().unwrap().run(&Alone);
    carry_out(&mut loaded, json!([path()]));
    loaded.step_with(&mut (), &mut (), &mut Given([made].into()));
}

#[test]
fn the_facilities_are_found_again_on_the_streets_of_the_day() {
    let mut run = town_run();
    let well = run.place.physical.water.handle("town-well").unwrap();
    let kinds = run.facility_kinds().to_vec();
    let counts: Vec<_> = kinds.iter().map(|kind| kind.facilities.len()).collect();
    assert_eq!(counts, [2, 0, 0]);
    assert_eq!(kinds[0].facilities[0].feature, FacilityFeature::Water(well));
    assert!(run.facility_access().is_none());

    // The segment that the well is on, how far it is from the street, and its level distance from
    // the market cross.
    let found = |run: &Run| {
        let access = run.facility_access().unwrap();
        assert_eq!(access.len(), 3);
        let place = access[0].places[0].unwrap();
        let Site::Segment(segment, _) = place.site else {
            panic!("a water feature is on a segment");
        };
        let streets = &run.place.physical.streets;
        let network = run.travel().unwrap().foot().network();
        let home = network.node_place(streets.nodes.handle("market-cross").unwrap());
        let near: Vec<_> = access[0].nearest().of(network, &home.unwrap()).collect();
        assert_eq!((near.len(), near[0].facility), (2, 0));
        let segment = streets.segments.id(segment).unwrap().to_string();
        (segment, place.aside, near[0].level)
    };
    step(&mut run);
    let (segment, aside, by_high_street) = found(&run);
    assert_eq!((segment.as_str(), aside), ("high-street-1", 100));

    // A street to the well itself.
    let end = node("add-street-node", "well-yard", [1100, 900], None);
    let ends = ["market-cross", "well-yard"];
    let lane = street("add-street-segment", "well-lane", ends, json!({}));
    carry_out(&mut run, json!([end, lane]));
    assert_eq!(found(&run).1, 100);
    let mut loaded = reloaded(&run);
    assert_eq!(loaded.facility_kinds(), kinds);
    for run in [&mut run, &mut loaded] {
        step(run);
        let (segment, aside, by_lane) = found(run);
        assert_eq!((segment.as_str(), aside), ("well-lane", 0));
        assert!(by_lane < by_high_street);
        assert_eq!(run.facility_kinds(), kinds);
    }
}

/// The middle of such a ring, by its area, is outside the coordinates that there are.
#[test]
fn a_facility_whose_ring_crosses_itself_has_a_place() {
    let ring = "[[0,0],[100000,0],[1,100000],[100000,1]]";
    let fountain =
        format!(r#"{{"id":"z-fountain","status":"canon","kind":"fountain","ring":{ring}}}"#);
    // Its parcel has no frontage.
    let bath = format!(
        r#"{{"id":"z-bath","status":"canon","parcel":"market-yard","kind":"bathhouse","height":500,"footprint":{ring}}}"#
    );
    let place = town_with(&[
        ("authored/water.jsonl", &fountain),
        ("authored/structures.jsonl", &bath),
    ]);
    let mut run = Run::new(place, town_run().ruleset, Seed(1)).unwrap();
    let mut loaded = reloaded(&run);
    for run in [&mut run, &mut loaded] {
        step(run);
        let access = run.facility_access().unwrap().iter();
        let places: Vec<_> = access.map(|kind| &kind.places[..]).collect();
        assert!(matches!(
            places[..],
            [[Some(_), Some(_), Some(_)], [], [Some(_)]]
        ));
    }
    assert_eq!(loaded.digest(), run.digest());
}

/// The town with lines added to some of its files, each given with its lines.
pub(in crate::travel) fn town_with(added: &[(&str, &str)]) -> Layers {
    let mut files = place_files(&town_run().place).unwrap();
    for (file, lines) in added {
        let text = files.get_mut(*file).unwrap();
        text.extend(lines.as_bytes());
        text.push(b'\n');
    }
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    Layers::load(&mut document).unwrap()
}

/// Tries to start a run in the town with `line` added to one of its files.
fn start_with(file: &str, line: &str) -> Result<Run, StartError> {
    Run::new(town_with(&[(file, line)]), town_run().ruleset, Seed(1))
}

#[test]
fn a_run_does_not_start_in_a_city_that_travel_cannot_take() {
    let street = |kind: &str, works: &str| {
        format!(
            r#"{{"id":"z","status":"canon","from":"market-cross","to":"back-lane-w","kind":"{kind}","works":[{works}],"width":30}}"#
        )
    };
    let far = r#"{"id":"z","status":"canon","at":[900000,0]}"#;
    let crossing = r#"{"id":"z","status":"canon","vertices":[[0,0,5],[2000,2000,9]]}"#;
    let cases = [
        (
            "authored/street-segments.jsonl",
            street("tunnel", ""),
            "the street segment `z`: there is no kind of leg `tunnel`",
        ),
        (
            "authored/street-segments.jsonl",
            street("road", r#""paving","moving-walkway""#),
            "the street segment `z`: there is no kind of work `moving-walkway`",
        ),
        ("authored/street-nodes.jsonl", far.to_owned(), "cells"),
        ("authored/breaklines.jsonl", crossing.to_owned(), "`z`"),
    ];
    for (file, line, message) in cases {
        let error = start_with(file, &line).err().expect(message).to_string();
        assert!(error.contains(message), "{error}");
    }
    assert!(start_with("authored/street-segments.jsonl", &street("road", "")).is_ok());
}

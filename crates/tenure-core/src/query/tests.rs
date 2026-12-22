//! Tests of the queries, against the fixture city in `tests/fixtures/city` and small cities built
//! here.

use std::path::PathBuf;

use super::*;
use crate::document::ParsedDocument;
use crate::layers::{LAYERS, Layers, PHYSICAL_LAYERS};

fn fixture() -> PhysicalLayers {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/city");
    let mut document = ParsedDocument::read_dir(&root, &LAYERS).unwrap();
    Layers::load(&mut document).unwrap().physical
}

/// A city of street nodes and segments only, each given as the lines of its file.
fn streets(nodes: &[&str], segments: &[&str]) -> PhysicalLayers {
    let file = |lines: &[&str]| lines.iter().map(|l| format!("{l}\n")).collect::<String>();
    let mut files = vec![(
        "authored/street-nodes.jsonl".to_owned(),
        file(nodes).into_bytes(),
    )];
    if !segments.is_empty() {
        files.push((
            "authored/street-segments.jsonl".to_owned(),
            file(segments).into_bytes(),
        ));
    }
    let mut document = ParsedDocument::from_files(files, &PHYSICAL_LAYERS).unwrap();
    PhysicalLayers::load(&mut document).unwrap()
}

/// A square of road from a at (0, 0) through b at (100, 0) or d at (0, 100) to c at (100, 100), a
/// canal from a to c across it, and a lane from e to f that joins nothing.
fn square() -> PhysicalLayers {
    streets(
        &[
            r#"{"id":"a","status":"canon","at":[0,0]}"#,
            r#"{"id":"b","status":"canon","at":[100,0]}"#,
            r#"{"id":"c","status":"canon","at":[100,100]}"#,
            r#"{"id":"d","status":"canon","at":[0,100]}"#,
            r#"{"id":"e","status":"canon","at":[500,0]}"#,
            r#"{"id":"f","status":"canon","at":[600,0]}"#,
        ],
        &[
            r#"{"id":"ab","status":"canon","from":"a","to":"b","kind":"road","width":10}"#,
            r#"{"id":"ad","status":"canon","from":"a","to":"d","kind":"road","width":10}"#,
            r#"{"id":"bc","status":"canon","from":"b","to":"c","kind":"road","width":10}"#,
            r#"{"id":"canal","status":"canon","from":"a","to":"c","kind":"canal","width":10}"#,
            r#"{"id":"dc","status":"canon","from":"d","to":"c","kind":"road","width":10}"#,
            r#"{"id":"ef","status":"canon","from":"e","to":"f","kind":"road","width":10}"#,
        ],
    )
}

fn place(text: &str) -> Place {
    text.parse().unwrap()
}

fn roads() -> Vec<String> {
    vec!["road".to_owned()]
}

fn found(layer: &'static str, id: &str, location: Where) -> Found {
    Found {
        layer,
        id: Id::new(id).unwrap(),
        location,
    }
}

fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

fn step(waypoint: Waypoint, distance: u64) -> Step {
    Step { waypoint, distance }
}

fn at(along: &str, offset: u64) -> Waypoint {
    Waypoint::Position {
        along: id(along),
        offset,
    }
}

fn node(node: &str, by: Option<&str>) -> Waypoint {
    Waypoint::Node {
        node: id(node),
        by: by.map(id),
    }
}

#[test]
fn a_piece_measures_its_length_to_the_nearest_decimetre() {
    let o = Point::new(0, 0);
    assert_eq!(piece_length(o, Point::new(3, 4)), 5);
    assert_eq!(piece_length(o, Point::new(1, 1)), 1);
    // The root of 6 is 2.45 and of 7 is 2.65.
    assert_eq!(piece_length(o, Point::new(1, 2)), 2);
    assert_eq!(piece_length(o, Point::new(2, 2)), 3);
    assert_eq!(piece_length(o, o), 0);
    // The root of 92,500 is 304.14, so the back lane's two pieces measure 304 each.
    let line = [
        Point::new(400, 1100),
        Point::new(700, 1150),
        Point::new(1000, 1100),
    ];
    assert_eq!(line_length(&line), 608);
    assert_eq!(line_length(&line[..1]), 0);
    assert_eq!(line_length(&[]), 0);
}

#[test]
fn what_is_at_a_point_inside_features() {
    let lookup = Lookup::new(&fixture());
    assert_eq!(
        lookup.at(Point::new(1100, 700)).unwrap(),
        vec![
            found("districts", "east-ward", Where::Inside),
            found("districts", "town", Where::Inside),
            found("city-blocks", "market-1", Where::Inside),
            found("parcels", "guildhall", Where::Inside),
            found("structures", "guildhall-hall", Where::Inside),
        ]
    );
}

#[test]
fn what_is_at_a_point_on_edges_and_points() {
    let lookup = Lookup::new(&fixture());
    // On the edge of the block and the parcel, and half the high street's width from its
    // centreline.
    assert_eq!(
        lookup.at(Point::new(1040, 700)).unwrap(),
        vec![
            found("districts", "east-ward", Where::Inside),
            found("districts", "town", Where::Inside),
            found("street-segments", "high-street-1", Where::Edge),
            found("city-blocks", "market-1", Where::Edge),
            found("parcels", "guildhall", Where::Edge),
        ]
    );
    // The well, on the line between two parcels.
    assert_eq!(
        lookup.at(Point::new(1100, 900)).unwrap(),
        vec![
            found("districts", "east-ward", Where::Inside),
            found("districts", "town", Where::Inside),
            found("water", "town-well", Where::On),
            found("city-blocks", "market-1", Where::Inside),
            found("parcels", "guildhall", Where::Edge),
            found("parcels", "market-1-g2-0", Where::Edge),
        ]
    );
    // On the riverbank's breakline, and the river's edge.
    let bank = lookup.at(Point::new(500, 400)).unwrap();
    assert!(bank.contains(&found("breaklines", "riverbank", Where::On)));
    let river = lookup.at(Point::new(500, 350)).unwrap();
    assert!(river.contains(&found("water", "river", Where::Edge)));
    assert!(!river.iter().any(|f| f.layer == "breaklines"));
}

#[test]
fn a_gate_is_found_as_the_wall_it_stands_in() {
    let lookup = Lookup::new(&fixture());
    let found_here = lookup.at(Point::new(1000, 1800)).unwrap();
    assert!(found_here.contains(&found("fortifications", "town-wall", Where::Inside)));
    assert!(found_here.contains(&found("street-nodes", "high-street-n", Where::On)));
    assert!(found_here.contains(&found("street-segments", "high-street-2", Where::Inside)));
    assert!(!found_here.iter().any(|f| f.id.as_str() == "north-gate"));
}

#[test]
fn nothing_is_at_a_point_outside_the_town() {
    let lookup = Lookup::new(&fixture());
    assert_eq!(lookup.at(Point::new(-100, -100)).unwrap(), vec![]);
    assert_eq!(
        lookup.at(Point::new(COORD_LIMIT_PLUS, 0)),
        Err(QueryError::PointBeyondLimit(Point::new(
            COORD_LIMIT_PLUS,
            0
        )))
    );
}

const COORD_LIMIT_PLUS: i32 = crate::geom::COORD_LIMIT + 1;

#[test]
fn a_point_lies_along_the_nearest_street_on_either_side() {
    let layers = fixture();
    let east = along(&layers, Point::new(1100, 700), None).unwrap();
    assert_eq!(
        east,
        Along {
            along: id("high-street-1"),
            side: Side::Right,
            offset: 200,
            length: 600,
            distance: 100,
        }
    );
    let west = along(&layers, Point::new(900, 700), None).unwrap();
    assert_eq!(
        (west.side, west.offset, west.distance),
        (Side::Left, 200, 100)
    );
    let on = along(&layers, Point::new(1000, 700), None).unwrap();
    assert_eq!((on.side, on.offset, on.distance), (Side::Centre, 200, 0));
}

#[test]
fn a_point_beyond_a_street_lies_at_its_end() {
    let layers = fixture();
    let before = along(&layers, Point::new(1000, 400), None).unwrap();
    assert_eq!(before.along, id("high-street-1"));
    assert_eq!(
        (before.side, before.offset, before.distance),
        (Side::Centre, 0, 100)
    );
    // At the market cross three segments meet, and the first by identifier is taken.
    let cross = along(&layers, Point::new(1000, 1100), None).unwrap();
    assert_eq!(cross.along, id("back-lane"));
    assert_eq!((cross.offset, cross.length, cross.distance), (608, 608, 0));
    let named = along(&layers, Point::new(1000, 1100), Some("high-street-2")).unwrap();
    assert_eq!((named.offset, named.length), (0, 700));
}

#[test]
fn a_point_equally_near_two_pieces_lies_along_the_first() {
    let layers = fixture();
    // Below the back lane's bend, 49.3 dm from both pieces.
    let bend = along(&layers, Point::new(700, 1100), Some("back-lane")).unwrap();
    assert_eq!(
        (bend.side, bend.offset, bend.distance),
        (Side::Right, 296, 49)
    );
}

#[test]
fn a_point_nearest_a_vertex_is_on_the_outside_of_its_turn() {
    let side = |line: [(i32, i32); 3], p: (i32, i32)| {
        // The same line and point turned over have the other side.
        let [found, mirrored] = [1, -1].map(|sign| {
            let point = |(x, y): (i32, i32)| Point::new(x, sign * y);
            let nearest = project(&line.map(point), point(p)).unwrap();
            assert_eq!(nearest.offset, 1000);
            nearest.side
        });
        let expected = match found {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
            Side::Centre => Side::Centre,
        };
        assert_eq!(mirrored, expected);
        found
    };
    // A sharp turn to the left: beyond its tip the point is left of the first piece, on the line
    // through it, and right of it.
    let sharp = [(0, 0), (1000, 0), (0, 500)];
    for p in [(1100, 20), (1100, 0), (1100, -20), (1100, 150)] {
        assert_eq!(side(sharp, p), Side::Right, "{p:?}");
    }
    // A shallow turn to the left.
    let shallow = [(0, 0), (1000, 0), (2000, 200)];
    assert_eq!(side(shallow, (1001, -20)), Side::Right);
    // No turn, a turn straight back, and the vertex itself.
    assert_eq!(side([(0, 0), (1000, 0), (2000, 0)], (1000, 20)), Side::Left);
    assert_eq!(
        side([(0, 0), (1000, 0), (500, 0)], (1100, 20)),
        Side::Centre
    );
    assert_eq!(side(sharp, (1000, 0)), Side::Centre);

    // Inside the turn, the nearest point is on a piece, whose side it is.
    let line = sharp.map(|(x, y)| Point::new(x, y));
    assert_eq!(
        project(&line, Point::new(500, 20)).unwrap().side,
        Side::Left
    );
}

#[test]
fn a_repeated_vertex_does_not_put_a_point_on_the_centre() {
    // The lane's first vertex repeats its first node, so its first piece has zero length.
    let layers = streets(
        &[
            r#"{"id":"a","status":"canon","at":[0,0]}"#,
            r#"{"id":"b","status":"canon","at":[100,0]}"#,
        ],
        &[
            r#"{"id":"lane","status":"canon","from":"a","to":"b","kind":"road","width":10,"via":[[0,0],[50,0],[50,0]]}"#,
        ],
    );
    let before = along(&layers, Point::new(-10, 10), None).unwrap();
    assert_eq!(
        (before.side, before.offset, before.length),
        (Side::Left, 0, 100)
    );
    let middle = along(&layers, Point::new(50, -10), None).unwrap();
    assert_eq!(
        (middle.side, middle.offset, middle.distance),
        (Side::Right, 50, 10)
    );
    let all_one_point = [Point::new(3, 3), Point::new(3, 3)];
    assert_eq!(
        pieces(&all_one_point),
        vec![(Point::new(3, 3), Point::new(3, 3))]
    );
    assert_eq!(line_length(&all_one_point), 0);
}

#[test]
fn along_reports_streets_it_cannot_use() {
    let layers = fixture();
    let p = Point::new(0, 0);
    assert_eq!(
        along(&layers, p, Some("guildhall")),
        Err(QueryError::WrongLayer {
            id: "guildhall".to_owned(),
            layer: "parcels",
            expected: "street-segments",
        })
    );
    assert_eq!(
        along(&layers, p, Some("nowhere")),
        Err(QueryError::UnknownFeature("nowhere".to_owned()))
    );
    let empty = streets(&[r#"{"id":"a","status":"canon","at":[0,0]}"#], &[]);
    assert_eq!(along(&empty, p, None), Err(QueryError::NoStreet));
    assert_eq!(
        along(&layers, Point::new(0, i32::MIN), None),
        Err(QueryError::PointBeyondLimit(Point::new(0, i32::MIN)))
    );
}

#[test]
fn a_route_runs_from_entrance_to_entrance() {
    let layers = fixture();
    let route = route(
        &layers,
        &place("guildhall-hall"),
        &place("west-1-g1-1"),
        None,
    )
    .unwrap();
    assert_eq!(route.distance, 808);
    assert_eq!(
        route.steps,
        vec![
            step(at("high-street-1", 250), 0),
            step(node("market-cross", Some("high-street-1")), 350),
            step(at("back-lane", 150), 808),
        ]
    );
}

#[test]
fn a_route_between_points_on_one_street_does_not_pass_a_node() {
    let layers = fixture();
    let route = route(&layers, &place("1100,700"), &place("900,650"), None).unwrap();
    assert_eq!(route.distance, 100 + 50 + 100);
    assert_eq!(
        route.steps,
        vec![
            step(
                Waypoint::Point {
                    point: Point::new(1100, 700)
                },
                0
            ),
            step(at("high-street-1", 200), 100),
            step(at("high-street-1", 150), 150),
            step(
                Waypoint::Point {
                    point: Point::new(900, 650)
                },
                250
            ),
        ]
    );
}

#[test]
fn a_route_runs_along_frontage_and_between_nodes() {
    let layers = fixture();
    // The parcel behind the guildhall fronts the high street up to 40 dm short of the market
    // cross, and the parcel across the back lane fronts it up to 308 dm short of the cross.
    let parcels = route(
        &layers,
        &place("market-1-g2-0"),
        &place("west-1-g1-0"),
        None,
    )
    .unwrap();
    assert_eq!(parcels.distance, 348);
    assert_eq!(
        parcels.steps,
        vec![
            step(at("high-street-1", 560), 0),
            step(node("market-cross", Some("high-street-1")), 40),
            step(at("back-lane", 300), 348),
        ]
    );
    // The guildhall's frontage meets that of the parcel behind it.
    let next = route(&layers, &place("guildhall"), &place("market-1-g2-0"), None).unwrap();
    assert_eq!(next.distance, 0);
    let nodes = route(
        &layers,
        &place("high-street-s"),
        &place("high-street-n"),
        None,
    )
    .unwrap();
    assert_eq!(nodes.distance, 1300);
    assert_eq!(
        nodes.steps,
        vec![
            step(node("high-street-s", None), 0),
            step(node("market-cross", Some("high-street-1")), 600),
            step(node("high-street-n", Some("high-street-2")), 1300),
        ]
    );
    let still = route(
        &layers,
        &place("market-cross"),
        &place("market-cross"),
        None,
    )
    .unwrap();
    assert_eq!(still.distance, 0);
    assert_eq!(still.steps, vec![step(node("market-cross", None), 0)]);
    let position = route(
        &layers,
        &place("high-street-2@700"),
        &place("high-street-1@600"),
        None,
    )
    .unwrap();
    assert_eq!(position.distance, 700);
}

#[test]
fn equal_routes_are_decided_by_the_first_node_settled() {
    let layers = square();
    let route = route(&layers, &place("a"), &place("c"), Some(&roads())).unwrap();
    assert_eq!(route.distance, 200);
    assert_eq!(
        route.steps,
        vec![
            step(node("a", None), 0),
            step(node("b", Some("ab")), 100),
            step(node("c", Some("bc")), 200),
        ]
    );
    // From the other end, b and d are both 100 dm away, and b is settled first by identifier.
    let back = super::route(&layers, &place("c"), &place("a"), Some(&roads())).unwrap();
    assert_eq!(back.steps[1], step(node("b", Some("bc")), 100));
}

#[test]
fn kinds_that_are_not_walked_are_left_out() {
    let layers = square();
    // The canal is 141 dm across the square.
    assert_eq!(
        route(&layers, &place("a"), &place("c"), None)
            .unwrap()
            .distance,
        141
    );
    assert_eq!(
        route(&layers, &place("canal@10"), &place("c"), Some(&roads())),
        Err(QueryError::NotWalked {
            segment: id("canal"),
            kind: id("canal"),
        })
    );
    // A point on the canal joins the nearest road instead.
    let snapped = route(&layers, &place("50,50"), &place("b"), Some(&roads())).unwrap();
    assert_eq!(snapped.steps[1], step(at("ab", 50), 50));
    assert_eq!(snapped.distance, 100);
}

#[test]
fn unreachable_places_are_reported() {
    let layers = square();
    assert_eq!(
        route(&layers, &place("a"), &place("f"), None),
        Err(QueryError::Unreachable)
    );
    assert_eq!(
        route(&layers, &place("e"), &place("ef@100"), None)
            .unwrap()
            .distance,
        100
    );
}

#[test]
fn places_that_are_not_on_the_streets_are_errors() {
    let layers = fixture();
    let check = |from: &str, error: QueryError| {
        assert_eq!(
            route(&layers, &place(from), &place("market-cross"), None),
            Err(error)
        );
    };
    check(
        "town",
        QueryError::WrongLayer {
            id: "town".to_owned(),
            layer: "districts",
            expected: "structures, parcels or street-nodes",
        },
    );
    check("nowhere", QueryError::UnknownFeature("nowhere".to_owned()));
    check(
        "market-1-g2-1",
        QueryError::NoAccess {
            id: "market-1-g2-1".to_owned(),
            lacks: "entrances",
        },
    );
    check(
        "high-street-1@601",
        QueryError::BeyondEnd {
            segment: id("high-street-1"),
            offset: 601,
            length: 600,
        },
    );
    check(
        "guildhall@1",
        QueryError::WrongLayer {
            id: "guildhall".to_owned(),
            layer: "parcels",
            expected: "street-segments",
        },
    );
    let kinds = vec!["footpath".to_owned()];
    assert_eq!(
        route(&layers, &place("guildhall"), &place("1,1"), Some(&kinds)),
        Err(QueryError::NoAccess {
            id: "guildhall".to_owned(),
            lacks: "frontage",
        })
    );
    assert_eq!(
        route(&layers, &place("1,1"), &place("guildhall"), Some(&kinds)),
        Err(QueryError::NoStreet)
    );
}

#[test]
fn walking_time_rounds_to_the_second() {
    // 80.8 m at 5 km an hour is 58.18 s.
    assert_eq!(walking_time(808, DEFAULT_WALKING_SPEED), 58);
    // 2.5 s rounds up.
    assert_eq!(walking_time(25, 3600), 3);
    assert_eq!(walking_time(0, 1), 0);
}

#[test]
fn places_parse_from_text() {
    assert_eq!(place("-5,10"), Place::Point(Point::new(-5, 10)));
    assert_eq!(
        place("high-street-1@250"),
        Place::Position {
            segment: "high-street-1".to_owned(),
            offset: 250,
        }
    );
    assert_eq!(place("guildhall"), Place::Feature("guildhall".to_owned()));
    for text in ["-5,10", "high-street-1@250", "guildhall"] {
        assert_eq!(place(text).to_string(), text);
    }
    assert!("1,a".parse::<Place>().is_err());
    assert!(parse_point("1").is_err());
    assert!("street@-1".parse::<Place>().is_err());
    assert!("".parse::<Place>().is_err());
}

#[test]
fn errors_read_as_sentences() {
    let messages = [
        QueryError::PointBeyondLimit(Point::new(1, 2)).to_string(),
        QueryError::NotWalked {
            segment: id("canal"),
            kind: id("canal"),
        }
        .to_string(),
        QueryError::NoStreet.to_string(),
        QueryError::Unreachable.to_string(),
    ];
    assert_eq!(
        messages,
        [
            "the point [1, 2] is beyond the coordinate limit",
            "the street segment `canal` is a canal, which is not walked",
            "there is no street segment to measure along or walk to",
            "no way along the streets joins the two places",
        ]
    );
}

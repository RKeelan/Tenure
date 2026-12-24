//! Tests of streets off the grid and the strips of lots along them.

use serde_json::{Value, json};
use tenure_core::finding::Severity;
use tenure_core::geom::{
    COORD_LIMIT, Location, Point, Rect, SegmentIntersection, locate, rings_overlap,
    segment_intersection, squared_distance_to_segment,
};
use tenure_core::layers::position::Side;
use tenure_core::random::{Purpose, Seed, Stream};
use tenure_core::validate::plausibility::reaches_carriageway;

use super::*;
use crate::line::Line;

/// A house 9 m deep, on a lot of its own.
pub(super) fn house() -> Lot {
    let dwelling = Dwelling::new("floor", FloorArea::Storey);
    Lot::new().building(Building::new("house", 600).depth(90).dwelling(dwelling))
}

/// A street that runs east, curves to the left and goes on straight, with a strip on each side.
fn curved() -> Town {
    let p = Point::new;
    let way = Way::new("bend", p(0, 0))
        .straight(p(400, 0), 60, "road")
        .curve([p(810, 72), p(1171, 281)], 60, "road")
        .straight(p(1401, 474), 60, "footpath")
        .rank("main")
        .name("The Bend");
    let north = Strip::new("north", "bend", Side::Left, (40, 1440), 250).lots(vec![
        house().width(120).depth(320),
        house().water(Water::new(
            "well",
            Spot {
                along: 40,
                back: 150,
            },
        )),
        house().width(80),
        house(),
        house().depth(300),
        house(),
        house(),
        house(),
        house(),
        house(),
        house(),
        house(),
        house(),
        house(),
    ]);
    let mut lots = vec![house().id("corner"), Lot::new().ground("market-place")];
    lots.resize(10, house());
    let south = Strip::new("south", "bend", Side::Right, (320, 1320), 200).lots(lots);
    Town {
        ways: vec![way],
        strips: vec![north, south],
        ..Town::default()
    }
}

/// A town of one random street, with a few lots along one side of it. The street turns by at most 27°
/// at each of its points if it is `gentle`, and otherwise by up to a right angle.
fn random_strip(n: u64, gentle: bool) -> Town {
    let mut stream = Stream::new(Seed(1), n, 0, Purpose(u32::from(gentle)));
    let mut below = |bound: u32| stream.below(u64::from(bound)) as u32;
    // Every third street is a narrow lane.
    let width = if n.is_multiple_of(3) {
        5 + below(15)
    } else {
        20 + below(90)
    };
    let mut way = Way::new("way", Point::new(0, 0));
    let (mut at, mut heading) = (Point::new(0, 0), None);
    let mut length: u32 = 0;
    for _ in 0..3 {
        let step = loop {
            let step = [(); 2].map(|()| i64::from(below(1001)) - 500);
            let turns = heading.is_some_and(|last: [i64; 2]| {
                let dot = last[0] * step[0] + last[1] * step[1];
                let cross = last[0] * step[1] - last[1] * step[0];
                dot < if gentle { 2 * cross.abs() } else { 0 }
            });
            if step[0] * step[0] + step[1] * step[1] >= 150 * 150 && !turns {
                break step;
            }
        };
        heading = Some(step);
        let to = Point::new(at.x + step[0] as i32, at.y + step[1] as i32);
        length += (step[0] * step[0] + step[1] * step[1]).isqrt() as u32;
        way = if below(2) == 0 {
            way.straight(to, width, "road")
        } else {
            way.curve([to], width, "road")
        };
        at = to;
    }
    let start = below(200);
    let mut end = start;
    let mut lots = Vec::new();
    loop {
        let (wide, deep) = (30 + below(170), 30 + below(370));
        // A curve is no shorter than its chord, but for the rounding of its pieces.
        if lots.len() == 6 || end + wide + 20 > length {
            break;
        }
        end += wide;
        // Rounding makes a lot shallower by less than 8 dm.
        let spot = Spot {
            along: below(wide + 1),
            back: below(23),
        };
        let building = Building::new("house", 600).depth(30 + below(deep - 29));
        let lot = Lot::new().width(wide).depth(deep).building(building);
        lots.push(lot.water(Water::new("well", spot)));
    }
    let side = [Side::Left, Side::Right][below(2) as usize];
    let strip = Strip::new("row", "way", side, (start, end), 100).lots(lots);
    Town {
        ways: vec![way],
        strips: vec![strip],
        ..Town::default()
    }
}

#[test]
fn random_strips_that_are_not_refused_validate() {
    for (gentle, least) in [(false, 250), (true, 800)] {
        let mut built = 0;
        for n in 0..1500 {
            let town = random_strip(n, gentle);
            if let Err(error) = town.build() {
                let Error::Description(message) = error else {
                    panic!("{error}");
                };
                assert!(!message.contains("is off the lot"), "{n}: {message}");
                continue;
            }
            built += 1;
            // A lot at a sharp bend can lie across the next stretch of its street, which is a
            // finding of plausibility and a warning.
            let mut findings = validate(&town_layers(&town), None);
            findings.retain(|finding| gentle || finding.severity == Severity::Error);
            assert!(findings.is_empty(), "{n}, gentle {gentle}: {findings:#?}");
        }
        assert!(built >= least, "only {built} strips were laid out");
    }
}

#[test]
fn a_lot_past_a_sharp_bend_fronts_only_the_stretch_it_lies_beside() {
    // Nearly all of the lot is along the first stretch, and its middle is on the other side of the
    // line of the second.
    let p = Point::new;
    let way = Way::new("way", p(0, 0))
        .straight(p(500, 0), 60, "road")
        .straight(p(700, -250), 60, "road");
    let strip = Strip::new("row", "way", Side::Left, (203, 503), 150).lots(vec![house()]);
    let town = Town {
        ways: vec![way],
        strips: vec![strip],
        ..Town::default()
    };
    let frontage = feature(&town, "parcels", "row-1")["frontage"].clone();
    let span = json!([{"along": "way-1", "side": "left", "from": 203, "to": 500}]);
    assert_eq!(frontage, span);
    let findings = validate(&town_layers(&town), None);
    assert!(
        findings.iter().all(|f| f.severity != Severity::Error),
        "{findings:#?}"
    );
}

/// The feature `id` of the layer `layer`.
pub(super) fn feature(town: &Town, layer: &str, id: &str) -> Value {
    let files = town.build().unwrap();
    text(&files, &format!("authored/{layer}.jsonl"))
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|feature| feature["id"] == id)
        .unwrap_or_else(|| panic!("no `{id}` in {layer}"))
}

#[test]
fn a_town_of_one_curved_street_validates_and_saves_back_to_the_same_bytes() {
    let town = curved();
    let layers = town_layers(&town);
    let findings = validate(&layers, Some(&ruleset()));
    assert!(findings.is_empty(), "{findings:#?}");
    let mut writer = DocumentWriter::new();
    layers.save(&mut writer).unwrap();
    assert_eq!(writer.finish().unwrap(), town.build().unwrap());
    assert_eq!(town.build().unwrap(), curved().build().unwrap());
}

#[test]
fn a_street_has_a_segment_for_each_stretch() {
    let town = curved();
    let segment = |n: usize| feature(&town, "street-segments", &format!("bend-{n}"));
    let ends = |n| [segment(n)["from"].clone(), segment(n)["to"].clone()];
    assert_eq!(ends(1), ["bend-node-1", "bend-node-2"]);
    assert_eq!(ends(3), ["bend-node-3", "bend-node-4"]);
    assert_eq!(segment(1).get("via"), None);
    let via = segment(2)["via"].clone();
    assert!(via.as_array().unwrap().contains(&json!([810, 72])));
    assert_eq!(
        (&segment(3)["kind"], &segment(3)["rank"]),
        (&json!("footpath"), &json!("main"))
    );
    let node = feature(&town, "street-nodes", "bend-node-3");
    assert_eq!(node["at"], json!([1171, 281]));
    let name = feature(&town, "names", "bend");
    assert_eq!(name["of"], json!(["bend-1", "bend-2", "bend-3"]));
}

#[test]
fn a_lot_past_a_junction_fronts_both_segments() {
    let mut town = curved();
    let span = |along: &str, from: u32, to: u32| json!({"along": along, "side": "right", "from": from, "to": to});
    let entrance =
        |town: &Town| feature(town, "structures", "corner-building")["entrances"].clone();
    // The first segment is 400 dm long, and the first two lots run from 320 to 420 and to 520.
    let frontage = feature(&town, "parcels", "corner")["frontage"].clone();
    assert_eq!(
        frontage,
        json!([span("bend-1", 320, 400), span("bend-2", 0, 20)])
    );
    let next = feature(&town, "parcels", "south-2")["frontage"].clone();
    assert_eq!(next, json!([span("bend-2", 20, 120)]));
    let at =
        |along: &str, offset: u32| json!([{"along": along, "side": "right", "offset": offset}]);
    assert_eq!(entrance(&town), at("bend-1", 370));
    // An entrance at a node is at the start of the segment after it.
    town.strips[1].along = (350, 1350);
    assert_eq!(entrance(&town), at("bend-2", 0));
}

#[test]
fn a_lots_own_depth_replaces_its_strips() {
    let town = curved();
    // The street runs along an axis here, so depths are exact.
    let ring = feature(&town, "parcels", "north-1")["ring"].clone();
    assert_eq!(ring, json!([[40, 30], [160, 30], [160, 350], [40, 350]]));
    let footprint = feature(&town, "structures", "north-1-building")["footprint"].clone();
    assert_eq!(
        footprint,
        json!([[40, 30], [160, 30], [160, 120], [40, 120]])
    );
    let storey = feature(&town, "dwellings", "north-1-building-dwelling-1");
    assert_eq!(storey["floor_area"], 108);
    let well = feature(&town, "water", "north-2-water-1");
    assert_eq!(well["at"], json!([200, 180]));
}

#[test]
fn streets_and_strips_that_cannot_be_laid_out_are_refused() {
    fn course(town: &mut Town, course: Course) {
        town.ways[0].stretches[1].course = course;
    }
    fn lot(town: &mut Town, change: impl Fn(Lot) -> Lot) {
        let first = &mut town.strips[0].lots[0];
        *first = change(first.clone());
    }
    let p = Point::new;
    let cases: Vec<(&str, Change)> = vec![
        ("no stretches", Box::new(|t| t.ways[0].stretches.clear())),
        ("no width", Box::new(|t| t.ways[0].stretches[0].width = 0)),
        (
            "through no points",
            Box::new(|t| course(t, Course::Curve(Vec::new()))),
        ),
        (
            "passes the point 2 twice running",
            Box::new(move |t| course(t, Course::Straight(p(400, 0).into()))),
        ),
        (
            "curves over more than 10000 dm after its point 2",
            Box::new(move |t| course(t, Course::Curve(vec![p(20_000, 0).into()]))),
        ),
        (
            "beyond the coordinate limit",
            Box::new(move |t| course(t, Course::Straight(p(i32::MAX, 0).into()))),
        ),
        (
            "has the work `paving` on its part 4",
            Box::new(|t| {
                t.ways[0].works = vec![StreetWork {
                    kind: "paving".into(),
                    segment: Some(4),
                }];
            }),
        ),
        (
            "is not a street off the grid",
            Box::new(|t| t.strips[0].way = "lane".into()),
        ),
        (
            "on neither side",
            Box::new(|t| t.strips[0].side = Side::Centre),
        ),
        ("not in order", Box::new(|t| t.strips[0].along = (500, 500))),
        ("not in order", Box::new(|t| t.strips[0].along.1 = 5000)),
        ("a row with no lots", Box::new(|t| t.strips[0].lots.clear())),
        (
            "the strip `south` has no room beside its street",
            Box::new(|t| t.strips[1].side = Side::Left),
        ),
        (
            "the lot `north-1` is less than 30 dm wide",
            Box::new(|t| lot(t, |lot| lot.width(29))),
        ),
        (
            "the lot `north-1` is less than 30 dm deep",
            Box::new(|t| lot(t, |lot| lot.depth(29))),
        ),
        (
            "is not from 1 to 60 dm deep",
            Box::new(|t| lot(t, |lot| lot.depth(60))),
        ),
        (
            "the building `north-1-building` is less than 30 dm deep",
            Box::new(|t| lot(t, |lot| lot.building(Building::new("house", 600).depth(20)))),
        ),
        (
            "is off the lot `north-1`",
            Box::new(|t| {
                let well = Water::new(
                    "well",
                    Spot {
                        along: 5,
                        back: 400,
                    },
                );
                lot(t, |lot| lot.water(well.clone()));
            }),
        ),
        (
            "turns by more than a right angle where its curve after the point 2",
            Box::new(move |t| course(t, Course::Curve(vec![p(300, 100).into()]))),
        ),
        (
            "a district, but no grid or closed wall",
            Box::new(|t| t.district = Some("town".into())),
        ),
        ("outside the grid", Box::new(|t| t.blocks = sample().blocks)),
    ];
    assert_refused(&curved(), cases);
    let mut town = sample();
    set_lots(&mut town, vec![Lot::new().depth(100)]);
    assert!(description_error(&town).contains("has a depth of its own"));
}

/// The street of [`curved`], with a lane that ends part-way along it, from the south.
fn meeting() -> Town {
    let mut town = curved();
    let p = Point::new;
    town.junctions = vec![Junction::along("lane-end", "bend", 200)];
    town.ways
        .push(Way::new("lane", p(150, -500)).straight("lane-end", 40, "road"));
    town.strips[1].along = (20, 1020);
    town
}

/// The findings of `town` that are errors, or all of them if `all`.
pub(super) fn findings(town: &Town, all: bool) -> Vec<tenure_core::finding::Finding> {
    let mut findings = validate(&town_layers(town), None);
    findings.retain(|finding| all || finding.severity == Severity::Error);
    findings
}

#[test]
fn a_street_that_ends_part_way_along_another_divides_it() {
    let town = meeting();
    let found = findings(&town, true);
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(
        feature(&town, "street-nodes", "lane-end")["at"],
        json!([200, 0])
    );
    let segment = |id: &str| feature(&town, "street-segments", id);
    let ends = |id: &str| [segment(id)["from"].clone(), segment(id)["to"].clone()];
    assert_eq!(ends("bend-1"), ["bend-node-1", "lane-end"]);
    assert_eq!(ends("bend-2"), ["lane-end", "bend-node-3"]);
    assert_eq!(ends("lane-1"), ["lane-node-1", "lane-end"]);
    assert_eq!(segment("bend-4")["kind"], "footpath");
    let name = feature(&town, "names", "bend");
    assert_eq!(name["of"], json!(["bend-1", "bend-2", "bend-3", "bend-4"]));
    // The lots opposite the lane run from 40 to 160 and on to 260 along the street.
    let frontage = feature(&town, "parcels", "north-2")["frontage"].clone();
    let span = |along: &str, from: u32, to: u32| json!({"along": along, "side": "left", "from": from, "to": to});
    assert_eq!(
        frontage,
        json!([span("bend-1", 160, 200), span("bend-2", 0, 60)])
    );
}

#[test]
fn a_strip_stops_short_of_a_street_that_meets_its_own() {
    let town = meeting();
    let shortened = town.shortened().unwrap();
    // The lane is at 200 along the street, so the first lots, on its nearer side, are left out.
    let left_out: Vec<&str> = shortened
        .iter()
        .filter(|lot| lot.width.is_none())
        .map(|lot| lot.lot.as_str())
        .collect();
    assert_eq!(left_out[0], "corner");
    assert!(shortened.iter().all(|lot| lot.strip == "south"));
    assert!(shortened.len() < 4, "{shortened:?}");
    assert!(curved().shortened().unwrap().is_empty());
}

#[test]
fn a_strip_stops_short_of_the_strip_before_it() {
    // Two streets at a right angle, with a strip in the corner of each.
    let p = Point::new;
    let strip =
        |id: &str, way: &str, side| Strip::new(id, way, side, (0, 600), 200).lots(vec![house(); 6]);
    let town = Town {
        junctions: vec![Junction::new("corner", Place::Point(p(0, 0)))],
        ways: vec![
            Way::new("east", "corner").straight(p(800, 0), 60, "road"),
            Way::new("north", "corner").straight(p(0, 800), 60, "road"),
        ],
        strips: vec![
            strip("first", "east", Side::Left),
            strip("second", "north", Side::Right),
        ],
        ..Town::default()
    };
    let found = findings(&town, true);
    assert!(found.is_empty(), "{found:#?}");
    let first = feature(&town, "city-blocks", "first")["ring"].clone();
    let xs: Vec<i64> = first
        .as_array()
        .unwrap()
        .iter()
        .map(|at| at[0].as_i64().unwrap())
        .collect();
    assert!((30..=45).contains(xs.iter().min().unwrap()), "{xs:?}");
    // The second starts behind the first, whose lots are 200 dm deep behind half the street.
    let lots: Vec<Shortened> = town.shortened().unwrap();
    let second: Vec<_> = lots.iter().filter(|lot| lot.strip == "second").collect();
    assert_eq!(second[0].width, None);
    assert_eq!(second[1].width, None);
    assert!(
        second[2]
            .width
            .is_some_and(|width| (60..=70).contains(&width))
    );
    assert_eq!(second.len(), 3);
}

#[test]
fn streets_meet_the_grid_at_its_crossings_and_part_way_along_its_streets() {
    let mut town = sample();
    let (west, south) = (town.north_south[0].clone(), town.east_west[0].clone());
    let crossing = Point::new(west.at, south.at);
    let crossing_node = format!("{}-x-{}", west.id, south.id);
    town.junctions = vec![Junction::along("corner", south.id.as_str(), 100)];
    let below = |dx: i32| Point::new(crossing.x + dx, crossing.y - 600);
    town.ways = vec![
        Way::new("lane", "corner").straight(below(100), 40, "road"),
        Way::new("fork", crossing_node.as_str()).straight(below(-400), 40, "road"),
    ];
    town.build().unwrap();
    let segment = |n: usize| feature(&town, "street-segments", &format!("{}-{n}", south.id));
    assert_eq!(segment(1)["to"], "corner");
    assert_eq!(segment(2)["from"], "corner");
    assert_eq!(
        feature(&town, "street-segments", "fork-1")["from"],
        crossing_node.as_str()
    );
    let found: Vec<_> = findings(&town, false);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_lot_past_a_change_of_width_is_as_far_back_as_the_wider_stretch_needs() {
    let mut town = curved();
    town.ways[0].stretches[0].width = 100;
    let found = findings(&town, true);
    assert!(found.is_empty(), "{found:#?}");
    // The street runs along an axis up to 400, and the lot runs from 320 to 420.
    let ring = feature(&town, "parcels", "corner")["ring"].clone();
    assert!(ring.as_array().unwrap().contains(&json!([320, -50])));
}

#[test]
fn junctions_that_cannot_be_laid_out_are_refused() {
    let p = Point::new;
    let along = |id: &str, street: &str, offset| Junction::along(id, street, offset);
    let cases: Vec<(&str, Change)> = vec![
        (
            "stops at `lane-end`, which is not a junction",
            Box::new(|t| t.junctions.clear()),
        ),
        (
            "is on `alley`, which is not a street",
            Box::new(move |t| t.junctions.push(along("other", "alley", 0))),
        ),
        (
            "is beyond the end of the street `bend`",
            Box::new(move |t| t.junctions[0] = along("lane-end", "bend", 9000)),
        ),
        (
            "no street stops at the junction `other`",
            Box::new(move |t| {
                t.junctions
                    .push(Junction::new("other", Place::Point(p(0, 9))))
            }),
        ),
        (
            "the junction `lane-end` is not the only one",
            Box::new(move |t| t.junctions.push(along("lane-end", "bend", 300))),
        ),
        (
            "are at one point",
            Box::new(move |t| t.junctions.push(along("other", "bend", 200))),
        ),
        (
            "whose own street depends on where `lane` is",
            Box::new(move |t| t.junctions[0] = along("lane-end", "lane", 100)),
        ),
        (
            "the streets `bend` and `path` meet where there is no junction",
            Box::new(move |t| {
                t.ways
                    .push(Way::new("path", p(100, -90)).straight(p(100, 90), 20, "footpath"));
            }),
        ),
        (
            "the street `path` is not joined",
            Box::new(move |t| {
                t.ways
                    .push(Way::new("path", p(0, 5000)).straight(p(500, 5000), 20, "footpath"));
            }),
        ),
    ];
    assert_refused(&meeting(), cases);
    // A crossing of the grid has a name already.
    let mut town = sample();
    let south = town.east_west[0].id.clone();
    town.junctions = vec![Junction::along("lane-end", south, 0)];
    assert!(description_error(&town).contains("is at the crossing"));
}

/// A town of a street with two to four others that meet it at various angles, or cross
/// it, with a strip on some of the sides of each.
fn random_network(n: u64) -> Town {
    let mut stream = Stream::new(Seed(1), n, 0, Purpose(2));
    let mut below = |bound: u32| stream.below(u64::from(bound)) as u32;
    let p = Point::new;
    let mut town = Town::default();
    // The middle street, which narrows or widens half-way at a point where it can bend.
    let (bend, first, second) = (below(601) as i32 - 300, 20 + below(80), 20 + below(80));
    let middle = Way::new("middle", p(0, 0)).straight(p(1200, 0), first, "road");
    town.ways.push(if below(2) == 0 {
        middle.straight(p(2400, bend), second, "road")
    } else {
        middle.curve([p(2400, bend)], second, "road")
    });
    let count = 2 + below(3);
    for i in 0..count {
        let id = format!("side-{i}");
        let junction = format!("junction-{i}");
        let offset = 200 + i * 500 + below(300);
        town.junctions
            .push(Junction::along(junction.as_str(), "middle", offset));
        let width = 15 + below(80);
        let (dx, dy) = (below(1401) as i32 - 700, 300 + below(500) as i32);
        let up = if below(2) == 0 { dy } else { -dy };
        let end = p(offset as i32 + dx, up);
        // A third of them cross the middle street.
        town.ways.push(if below(3) == 0 {
            let start = p(offset as i32 - dx, -up);
            Way::new(id, start)
                .straight(junction.as_str(), width, "road")
                .straight(end, width, "road")
        } else {
            Way::new(id, junction.as_str()).straight(end, width, "road")
        });
    }
    let ways: Vec<String> = town.ways.iter().map(|way| way.id.clone()).collect();
    for way in ways {
        let lots = if way == "middle" { 20 } else { 2 };
        for (side, name) in [(Side::Left, "left"), (Side::Right, "right")] {
            if below(4) == 0 {
                continue;
            }
            let wide = 60 + below(50);
            let start = below(60);
            let strip = Strip::new(
                format!("{way}-{name}"),
                way.as_str(),
                side,
                (start, start + lots * wide),
                100 + below(200),
            );
            let well = Water::new(
                "well",
                Spot {
                    along: below(60),
                    back: 40,
                },
            );
            let lots = vec![house().water(well); lots as usize];
            town.strips.push(strip.lots(lots));
        }
    }
    town
}

/// A town of a street with a bend, one that forks from it at under 30°, one that forks from it just
/// before its end, where another goes on, and a lane that cuts off the bend. Some have strips.
fn random_forks(n: u64) -> Town {
    let mut stream = Stream::new(Seed(1), n, 0, Purpose(5));
    let mut below = |bound: u32| stream.below(u64::from(bound)) as u32;
    let p = Point::new;
    let mut width = || 15 + below(90);
    let widths = [(); 5].map(|()| width());
    // The middle street runs east and turns by up to 63° to one side.
    let side = if below(2) == 0 { 1 } else { -1 };
    let (dx, dy) = (400 + below(400) as i32, side * below(800) as i32);
    let end = p(1200 + dx, dy);
    let length = i64::from(dx * dx + dy * dy).isqrt() as i32;
    let mut turned = || {
        // The tangent of the angle of a fork, in hundredths.
        let tangent = 10 + below(45) as i32;
        if below(2) == 0 { tangent } else { -tangent }
    };
    let (first, last) = (turned(), turned());
    let fork = 200 + below(400);
    let late = 20 + below(130) as i32;
    let near = p(1200 + dx - dx * late / length, dy - dy * late / length);
    let past = |along: i32, across: i32| along * 800 / length + across * last * 8 / length;
    let along = |id: &str, offset| Junction::along(id, "middle", offset);
    let cut = (700 + below(400), 1300 + below(150));
    let ways = [
        Way::new("middle", p(0, 0))
            .straight(p(1200, 0), widths[0], "road")
            .straight("late-start", widths[1], "road")
            .straight("end", widths[1], "road"),
        Way::new("fork", "fork-start").straight(p(fork as i32 + 800, 8 * first), widths[2], "road"),
        Way::new("late", "late-start").straight(
            p(near.x + past(dx, -dy), near.y + past(dy, dx)),
            widths[3],
            "road",
        ),
        Way::new("on", "end").straight(
            p(end.x + below(601) as i32 - 300, end.y + 500 * side),
            widths[4],
            "road",
        ),
        Way::new("cut", "cut-start").straight("cut-end", 15 + below(90), "road"),
    ];
    let mut town = Town {
        ways: ways.into(),
        ..Town::default()
    };
    town.junctions = vec![
        along("fork-start", fork),
        along("cut-start", cut.0),
        along("cut-end", cut.1),
        Junction::new("end", Place::Point(end)),
        Junction::new("late-start", Place::Point(near)),
    ];
    // Without a street, its junctions are not needed either.
    for (way, junctions) in [
        ("fork", &["fork-start"][..]),
        ("cut", &["cut-start", "cut-end"]),
    ] {
        if below(3) == 0 {
            town.ways.retain(|other| other.id != way);
            town.junctions
                .retain(|other| !junctions.contains(&&*other.id));
        }
    }
    for way in town.ways.iter().map(|way| way.id.clone()) {
        let lots = if way == "middle" { 14 } else { 4 };
        for (side, name) in [(Side::Left, "left"), (Side::Right, "right")] {
            let (start, wide) = (below(60), 50 + below(50));
            let depth = 100 + below(150);
            if below(3) == 0 {
                continue;
            }
            let along = (start, start + lots * wide);
            let strip = Strip::new(format!("{way}-{name}"), way.as_str(), side, along, depth);
            town.strips.push(strip.lots(vec![house(); lots as usize]));
        }
    }
    town
}

/// Lays out the towns that `random` gives for the numbers below `count`, without the strips that
/// have no room, and checks that they validate and that their strips are no shorter than they need
/// to be. It then checks them with `check`, and gives how many were laid out and how many of those
/// had a strip shortened.
fn check_networks(
    count: u64,
    random: impl Fn(u64) -> Town,
    check: impl Fn(&Town, u64),
) -> (u32, u32) {
    let (mut built, mut shortened) = (0, 0);
    for n in 0..count {
        let mut town = random(n);
        // A strip with no room at all is refused, and the town can be laid out without it.
        let laid_out = loop {
            match town.build() {
                Ok(_) => break true,
                Err(Error::Description(message)) => {
                    let strip = message
                        .strip_suffix("` has no room beside its street")
                        .and_then(|message| message.strip_prefix("the strip `"));
                    let refused = town
                        .strips
                        .iter()
                        .position(|other| Some(&*other.id) == strip);
                    let Some(refused) = refused else {
                        // Two of the side streets can meet, away from the middle one.
                        let known = [
                            "there is no junction",
                            "too tight",
                            "bends inwards",
                            "60 degrees",
                            "less than 30 dm wide",
                            "is not in order along its street",
                        ];
                        assert!(known.iter().any(|k| message.contains(k)), "{n}: {message}");
                        break false;
                    };
                    assert_no_lot_is_clear(&town, refused);
                    town.strips.remove(refused);
                }
                Err(error) => panic!("{n}: {error}"),
            }
        };
        if !laid_out {
            continue;
        }
        built += 1;
        shortened += u32::from(!town.shortened().unwrap().is_empty());
        let found = findings(&town, true);
        assert!(found.is_empty(), "{n}: {found:#?}");
        assert_kept_where_clear(&town);
        check(&town, n);
    }
    (built, shortened)
}

/// Checks the first `count` of each kind of random network.
fn check_random_networks(count: u64) {
    let (built, shortened) = check_networks(count, random_network, |town, n| {
        assert_clear(town);
        assert_unmoved_by_a_junction(town, n);
    });
    assert!(u64::from(built) >= count / 2, "only {built} were laid out");
    assert!(
        u64::from(shortened) >= count / 2,
        "only {shortened} had strips shortened"
    );
    let (built, shortened) = check_networks(count, random_forks, |_, _| {});
    assert!(u64::from(built) >= count / 4, "only {built} were laid out");
    assert!(
        u64::from(shortened) >= count / 4,
        "only {shortened} had strips shortened"
    );
}

#[test]
fn random_networks_of_streets_that_are_not_refused_validate() {
    check_random_networks(80);
}

#[test]
#[ignore = "a thousand of each kind of network, for the nightly run"]
fn many_random_networks_of_streets_that_are_not_refused_validate() {
    check_random_networks(1000);
}

/// The features of the layer `layer` in `files`.
pub(super) fn features(files: &BTreeMap<String, Vec<u8>>, layer: &str) -> Vec<Value> {
    let file = format!("authored/{layer}.jsonl");
    let lines = files.get(&file).map(|_| text(files, &file));
    let lines = lines.unwrap_or_default();
    lines
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The point written as `value`.
pub(super) fn point(value: &Value) -> Point {
    let part = |n: usize| i32::try_from(value[n].as_i64().unwrap()).unwrap();
    Point::new(part(0), part(1))
}

/// The points of the list `value`, which can be missing.
pub(super) fn points(value: &Value) -> Vec<Point> {
    value.as_array().into_iter().flatten().map(point).collect()
}

/// Asserts that no lot of `town` stands in a street other than its own, in the wall or in a line of
/// water, but for a decimetre of rounding. A street is measured along all of its line, junctions included, except
/// near an end, which is square, and further from one on another street, since it can reach past that
/// street there. Near a node where it becomes narrower, it is measured as that much narrower.
pub(super) fn assert_clear(town: &Town) {
    let files = town.build().unwrap();
    let nodes: BTreeMap<String, Point> = features(&files, "street-nodes")
        .iter()
        .map(|node| (node["id"].to_string(), point(&node["at"])))
        .collect();
    let of = |segment: &str| segment.rsplit_once('-').unwrap().0.to_owned();
    // Each piece of a street, of the wall or of water: what it is of, its line and its width.
    let mut lines: Vec<(String, Vec<Point>, u32)> = Vec::new();
    // The number of segments of each street that end at each point.
    let mut ends: BTreeMap<(String, i32, i32), u32> = BTreeMap::new();
    // The least width of each street at each of its nodes.
    let mut least: BTreeMap<(String, i32, i32), u32> = BTreeMap::new();
    for segment in features(&files, "street-segments") {
        let street = of(segment["id"].as_str().unwrap());
        let node = |end: &str| nodes[&segment[end].to_string()];
        let line = [
            vec![node("from")],
            points(&segment["via"]),
            vec![node("to")],
        ]
        .concat();
        let width = u32::try_from(segment["width"].as_u64().unwrap()).unwrap();
        for end in [node("from"), node("to")] {
            let at = (street.clone(), end.x, end.y);
            *ends.entry(at.clone()).or_default() += 1;
            let least = least.entry(at).or_insert(width);
            *least = width.min(*least);
        }
        lines.push((street, line, width));
    }
    for layer in ["fortifications", "water"] {
        for barrier in features(&files, layer) {
            let Some(width) = barrier["width"].as_u64() else {
                continue;
            };
            let name = match layer {
                "water" => barrier["id"].to_string(),
                _ => "the wall".into(),
            };
            let line = points(&barrier["line"]);
            for end in [line[0], line[line.len() - 1]] {
                *ends.entry((name.clone(), end.x, end.y)).or_default() += 1;
            }
            lines.push((name, line, u32::try_from(width).unwrap()));
        }
    }
    let parcels: Vec<_> = features(&files, "parcels")
        .into_iter()
        .map(|parcel| {
            let own = of(parcel["frontage"][0]["along"].as_str().unwrap());
            (parcel["id"].to_string(), own, points(&parcel["ring"]))
        })
        .collect();
    for (street, line, width) in &lines {
        let line = Line::new(line).unwrap();
        let half = width / 2;
        // Each end of the street or barrier, and how much of it is left out there.
        let ends: Vec<(Point, u32)> = ends
            .iter()
            .filter(|((of, _, _), count)| of == street && **count == 1)
            .map(|(&(_, x, y), _)| {
                let others = ends
                    .iter()
                    .filter(|((of, a, b), _)| of != street && (*a, *b) == (x, y));
                let on_another = others.map(|(_, count)| count).sum::<u32>() >= 2;
                (
                    Point::new(x, y),
                    if on_another { 3 * half } else { half + 1 },
                )
            })
            .collect();
        for offset in (0..=line.length()).step_by(10) {
            let p = line.beside(offset, Side::Centre, 0).unwrap();
            let at_end = |&(end, reach): &(Point, u32)| {
                squared_distance_to_segment(p, end, end).is_within(reach)
            };
            if ends.iter().any(at_end) {
                continue;
            }
            let narrower = least.iter().filter(|((of, x, y), _)| {
                let node = Point::new(*x, *y);
                of == street && squared_distance_to_segment(p, node, node).is_within(half + 1)
            });
            let half = narrower.map(|(_, width)| width / 2).fold(half, u32::min);
            for (parcel, own, ring) in &parcels {
                let near = Rect::of_points(ring).unwrap().expanded(half);
                if own == street || !near.intersects(&Rect::new(p, p)) {
                    continue;
                }
                let edges = ring.iter().zip(ring.iter().cycle().skip(1));
                let mut distances = edges.map(|(&a, &b)| squared_distance_to_segment(p, a, b));
                assert!(
                    locate(p, ring) != Location::Inside
                        && !distances.any(|d| d.is_within(half.saturating_sub(2))),
                    "{parcel} is in {street} at {p:?}"
                );
            }
        }
    }
}

/// For each lot of the `n`th strip of `town`, whether all of the
/// lot as it is described is well clear of the streets it does not front and of the strips before
/// its own, which are in `files`, and as clear of every street as validation needs.
fn clear_lots(town: &Town, files: &BTreeMap<String, Vec<u8>>, n: usize) -> Vec<bool> {
    let strip = &town.strips[n];
    let way = |id: &str| town.ways.iter().find(|way| way.id == id).unwrap();
    // The strip on its street alone, with the points of the street's junctions as they are.
    let nodes = features(files, "street-nodes");
    let courses = way(&strip.way).stretches.iter();
    let stops = courses.flat_map(|stretch| match &stretch.course {
        Course::Straight(to) => std::slice::from_ref(to),
        Course::Curve(through) => through.as_slice(),
    });
    let junctions = std::iter::once(&way(&strip.way).start).chain(stops);
    let junctions = junctions.filter_map(|stop| match stop {
        Stop::Junction(id) => {
            let node = nodes.iter().find(|node| node["id"] == id.as_str()).unwrap();
            Some(Junction::new(id.as_str(), Place::Point(point(&node["at"]))))
        }
        Stop::Point(_) => None,
    });
    let alone = Town {
        junctions: junctions.collect(),
        ways: vec![way(&strip.way).clone()],
        strips: vec![strip.clone()],
        ..Town::default()
    };
    let Ok(alone_files) = alone.build() else {
        return vec![false; strip.lots.len()];
    };
    let shortened = alone.shortened().unwrap();
    let parcels = features(&alone_files, "parcels");

    let earlier: Vec<Vec<Point>> = features(files, "city-blocks")
        .iter()
        .filter(|block| {
            town.strips[..n]
                .iter()
                .any(|strip| block["id"] == strip.id.as_str())
        })
        .map(|block| points(&block["ring"]))
        .collect();
    let mut streets: Vec<(Vec<Point>, u32)> = Vec::new();
    let mut segments: Vec<(Vec<Point>, u32)> = Vec::new();
    for segment in features(files, "street-segments") {
        let (id, _) = segment["id"].as_str().unwrap().rsplit_once('-').unwrap();
        let node = |end: &str| {
            let node = nodes.iter().find(|node| node["id"] == segment[end]);
            point(&node.unwrap()["at"])
        };
        let via = points(&segment["via"]);
        let line = [vec![node("from")], via, vec![node("to")]].concat();
        let width = u32::try_from(segment["width"].as_u64().unwrap()).unwrap();
        segments.push((line.clone(), width));
        // A side street that ends on the middle one is on one side of it.
        let ends_there = id.starts_with("side-") && way(id).stretches.len() == 1;
        let other_side = strip.way == "middle" && ends_there && {
            let Course::Straight(Stop::Point(end)) = &way(id).stretches[0].course else {
                panic!("a street that ends on the middle one is straight");
            };
            (end.y > 0) != (strip.side == Side::Left)
        };
        if id == strip.way || other_side {
            continue;
        }
        let half = width / 2;
        // The corner at a bend is further from the line than the street's edges.
        streets.push((line, half + half / 8 + 3));
    }
    (1..=strip.lots.len())
        .map(|lot| {
            let id = format!("{}-{lot}", strip.id);
            if shortened.iter().any(|lot| lot.lot == id) {
                return false;
            }
            let parcel = parcels.iter().find(|parcel| parcel["id"] == id.as_str());
            let ring = points(&parcel.unwrap()["ring"]);
            let reached =
                |(line, width): &(Vec<Point>, u32)| reaches_carriageway(&ring, line, *width);
            !segments.iter().any(reached)
                && !earlier.iter().any(|block| rings_overlap(block, &ring))
                && !streets
                    .iter()
                    .any(|(line, reach)| is_near(&ring, line, *reach))
        })
        .collect()
}

/// Whether some point of `line` is within `reach` of the land within `ring`.
fn is_near(ring: &[Point], line: &[Point], reach: u32) -> bool {
    let edges = || ring.iter().zip(ring.iter().cycle().skip(1));
    let within = |p, a, b| squared_distance_to_segment(p, a, b).is_within(reach);
    line.iter().any(|&p| locate(p, ring) != Location::Outside)
        || line.windows(2).any(|w| {
            edges().any(|(&a, &b)| {
                segment_intersection(w[0], w[1], a, b) != SegmentIntersection::Disjoint
                    || within(a, w[0], w[1])
                    || within(w[0], a, b)
                    || within(w[1], a, b)
            })
        })
}

/// Asserts that every lot of the `n`th strip of `town`, which is refused for want of room, has
/// something in its way.
fn assert_no_lot_is_clear(town: &Town, n: usize) {
    let mut before = town.clone();
    before.strips.truncate(n);
    let clear = clear_lots(town, &before.build().unwrap(), n);
    assert!(!clear.contains(&true), "{}: {clear:?}", town.strips[n].id);
}

/// Asserts that no lot of `town` is made narrower or left out if nothing is in its way, but where a
/// longer part of its strip is kept.
fn assert_kept_where_clear(town: &Town) {
    let files = town.build().unwrap();
    let shortened = town.shortened().unwrap();
    for (n, strip) in town.strips.iter().enumerate() {
        let clear = clear_lots(town, &files, n);
        let count = strip.lots.len();
        let whole = (strip.along.1 - strip.along.0) / u32::try_from(count).unwrap();
        let width = |lot: usize| {
            let id = format!("{}-{}", strip.id, lot + 1);
            let changed = shortened.iter().find(|shortened| shortened.lot == id);
            changed.map_or(whole, |lot| lot.width.unwrap_or(0))
        };
        let kept: u32 = (0..count).map(width).sum();
        for lot in (0..count).filter(|&lot| clear[lot]) {
            let place = format!("the lot {} of `{}`", lot + 1, strip.id);
            assert!([0, whole].contains(&width(lot)), "{place} is narrower");
            if width(lot) > 0 {
                continue;
            }
            let beside = [lot.wrapping_sub(1), lot + 1];
            assert!(
                beside
                    .iter()
                    .all(|&other| other >= count || width(other) != whole),
                "{place} is left out beside one kept whole"
            );
            let run = clear[lot..].iter().take_while(|&&clear| clear).count();
            assert!(
                whole * u32::try_from(run).unwrap() <= kept,
                "{place} is left out of a longer part than is kept"
            );
        }
    }
}

/// Asserts that a junction part-way along the street `middle` of `town`, at which no other street
/// stops, moves none of its lots and buildings.
fn assert_unmoved_by_a_junction(town: &Town, n: u64) {
    let mut stream = Stream::new(Seed(1), n, 0, Purpose(3));
    let mut with = town.clone();
    let offset = 1 + stream.below(2300) as u32;
    with.junctions
        .push(Junction::along("extra", "middle", offset));
    let after = match with.build() {
        Ok(files) => files,
        // The junction can be at another, or so near one that a street at a sharp angle meets it.
        Err(Error::Description(message))
            if message.contains("are at one point") || message.contains("there is no junction") =>
        {
            return;
        }
        Err(error) => panic!("{n}: {error}"),
    };
    let before = town.build().unwrap();
    let rings = |files, layer, ring: &str| -> Vec<(Value, Value)> {
        let features: Vec<Value> = features(files, layer);
        features
            .iter()
            .map(|feature| (feature["id"].clone(), feature[ring].clone()))
            .collect()
    };
    for (layer, ring) in [("parcels", "ring"), ("structures", "footprint")] {
        assert_eq!(
            rings(&before, layer, ring),
            rings(&after, layer, ring),
            "{n}: a junction at {offset}"
        );
    }
    assert_eq!(town.shortened().unwrap(), with.shortened().unwrap());
}

/// A walled town of four streets, with gates at some of their ends, and two streets off the grid
/// between it and the wall, with strips of lots.
fn random_walled(n: u64) -> Town {
    let mut stream = Stream::new(Seed(1), n, 0, Purpose(4));
    let mut below = |bound: u32| stream.below(u64::from(bound)) as u32;
    let p = Point::new;
    let mut street = |id: &str, at| Street::new(id, at, 30 + below(60), "road");
    let north_south = vec![street("a", 0), street("b", 600)];
    let east_west = vec![street("c", 0), street("d", 500)];
    let distance = 500 + below(400);
    let mut wall = Wall::new("wall", "town-wall", distance, 10 + below(30));
    for (street, side) in [
        ("a", Face::North),
        ("a", Face::South),
        ("b", Face::North),
        ("b", Face::South),
        ("c", Face::East),
        ("d", Face::East),
        ("d", Face::West),
    ] {
        if below(4) > 0 {
            wall = wall.gate(Gate::new(street, side, "gate"));
        }
    }
    let out = distance as i32;
    let ways = vec![
        Way::new("gap-lane", "gap").straight(
            p(150 + below(301) as i32, 440 + out),
            15 + below(60),
            "road",
        ),
        Way::new("corner-lane", "b-x-d").straight(
            p(600 + out - below(200) as i32, 500 + out - below(200) as i32),
            15 + below(60),
            "road",
        ),
    ];
    let mut strips = Vec::new();
    for way in &ways {
        for (side, name) in [(Side::Left, "left"), (Side::Right, "right")] {
            let (start, wide) = (40 + below(40), 60 + below(40));
            let id = format!("{}-{name}", way.id);
            let along = (start, start + 3 * wide);
            let strip = Strip::new(id, way.id.as_str(), side, along, 100 + below(250));
            strips.push(strip.lots(vec![house(); 3]));
        }
    }
    Town {
        north_south,
        east_west,
        wall: Some(wall),
        junctions: vec![Junction::along("gap", "d", 200 + below(200))],
        ways,
        strips,
        ..Town::default()
    }
}

#[test]
fn random_strips_keep_clear_of_walls_and_the_roads_to_gates() {
    check_random_walled(80);
}

#[test]
#[ignore = "five hundred towns, for the nightly run"]
fn many_random_strips_keep_clear_of_walls_and_the_roads_to_gates() {
    check_random_walled(500);
}

/// Takes the strips that have no room out of `town`. It gives the message if the town is refused for
/// another reason.
pub(super) fn without_refused_strips(town: &mut Town) -> Result<(), String> {
    loop {
        let message = match town.build() {
            Ok(_) => return Ok(()),
            Err(Error::Description(message)) => message,
            Err(error) => return Err(error.to_string()),
        };
        let strip = message
            .strip_suffix("` has no room beside its street")
            .and_then(|message| message.strip_prefix("the strip `"));
        let Some(strip) = strip else {
            return Err(message);
        };
        town.strips.retain(|other| other.id != strip);
    }
}

/// Checks the first `count` of the random walled towns.
fn check_random_walled(count: u64) {
    let (mut built, mut shortened) = (0, 0);
    for n in 0..count {
        let mut town = random_walled(n);
        without_refused_strips(&mut town).unwrap_or_else(|message| panic!("{n}: {message}"));
        built += u64::from(!town.strips.is_empty());
        shortened += u64::from(!town.shortened().unwrap().is_empty());
        let found = findings(&town, true);
        assert!(found.is_empty(), "{n}: {found:#?}");
        assert_clear(&town);
    }
    assert!(built >= count * 4 / 5, "only {built} towns kept a strip");
    assert!(
        shortened >= count / 5,
        "only {shortened} towns had one shortened"
    );
}

#[test]
fn a_street_through_a_block_of_the_grid_is_refused() {
    let mut town = sample();
    town.ways = vec![
        Way::new("short-cut", "west-street-x-south-street").straight(
            "middle-street-x-market-street",
            40,
            "road",
        ),
    ];
    let error = description_error(&town);
    assert!(
        error.contains("the street `short-cut` runs through the block `south-west`"),
        "{error}"
    );
}

#[test]
fn a_lot_too_narrow_for_its_dwellings_is_left_out() {
    // The third lot of the strip is 100 dm wide, and a lane leaves room for a little less.
    let width = |area| {
        let mut town = meeting();
        town.strips[1].along = (10, 1010);
        let dwelling = Dwelling::new("floor", FloorArea::SquareMetres(area));
        let building = Building::new("house", 600).depth(90).dwelling(dwelling);
        town.strips[1].lots[2] = Lot::new().building(building);
        let found = findings(&town, true);
        assert!(found.is_empty(), "{found:#?}");
        let shortened = town.shortened().unwrap();
        let lot = shortened.iter().find(|lot| lot.lot == "south-3");
        lot.expect("the lot is in the lane's way").width
    };
    assert!(width(60).is_some_and(|width| (80..100).contains(&width)));
    assert_eq!(width(90), None);
}

#[test]
fn a_town_that_names_a_feature_of_a_lot_left_out_is_refused() {
    let name = |mut town: Town| {
        let spot = Spot {
            along: 10,
            back: 50,
        };
        let mut spring = Water::new("well", spot);
        spring.id = Some("spring".into());
        town.strips[1].lots[0] = house().id("corner").water(spring);
        let mut fed = Water::new("well", WaterSite::Point(Point::new(0, 900)));
        fed.fed_by = vec!["spring".into()];
        town.water = vec![fed];
        town
    };
    name(curved()).layers().unwrap();
    assert_eq!(
        description_error(&name(meeting())),
        "there is no room for the lot `corner`, but `water-1` names its feature `spring`"
    );
}

#[test]
fn a_junction_does_not_move_the_lots_of_its_street() {
    // The two parts of a slanting street can round to a length that is not the whole street's.
    let p = Point::new;
    let mut town = Town {
        ways: vec![Way::new("way", p(0, 0)).straight(p(707, 708), 60, "road")],
        strips: vec![Strip::new("row", "way", Side::Left, (1, 1001), 200).lots(vec![house(); 10])],
        ..Town::default()
    };
    let parcels = |town: &Town| -> Vec<Value> {
        let parcels = features(&town.build().unwrap(), "parcels");
        parcels.iter().map(|lot| lot["ring"].clone()).collect()
    };
    let before = parcels(&town);
    for offset in (50..1000).step_by(50) {
        town.junctions = vec![Junction::along("extra", "way", offset)];
        assert_eq!(parcels(&town), before, "{offset}");
        let found = findings(&town, true);
        assert!(found.is_empty(), "{offset}: {found:#?}");
    }
}

#[test]
fn a_mistake_in_a_lot_that_something_is_in_the_way_of_is_refused() {
    // The lane is in the way of the second lot, and the first is left out with it.
    let refused = |n: usize, lot: Lot| {
        let mut town = meeting();
        town.strips[1].lots[n] = lot;
        description_error(&town)
    };
    for n in [0, 1] {
        let shallow = refused(n, house().building(Building::new("house", 600).depth(20)));
        assert!(
            shallow.contains("-building` is less than 30 dm deep"),
            "{shallow}"
        );
        let spot = Spot {
            along: 40,
            back: 250,
        };
        let off = refused(n, house().water(Water::new("well", spot)));
        assert!(off.contains("250 dm back is off the lot"), "{off}");
    }
}

#[test]
fn a_point_near_the_rear_of_a_lot_stays_on_what_is_left_of_it() {
    // The sides of the lot run back in steps of (1, 1) and (3, 4), and so for 199 and 200 dm. A lane
    // is in the way of its end, and the side it is left with runs back in steps of (10, 11), for
    // 193 dm.
    let p = Point::new;
    let way = Way::new("way", p(0, 0))
        .straight(p(200, -200), 60, "road")
        .straight(p(420, -400), 60, "road")
        .straight(p(820, -700), 60, "road");
    let spot = Spot {
        along: 370,
        back: 197,
    };
    let lot = Lot::new().water(Water::new("well", spot));
    let mut town = Town {
        ways: vec![way],
        strips: vec![Strip::new("row", "way", Side::Left, (240, 620), 200).lots(vec![lot])],
        ..Town::default()
    };
    town.build().unwrap();
    town.junctions = vec![Junction::along("lane-end", "way", 575)];
    town.ways
        .push(Way::new("lane", "lane-end").straight(p(716, -66), 40, "road"));
    let shortened = town.shortened().unwrap();
    let width = shortened[0].width;
    assert!(
        width.is_some_and(|width| (305..=315).contains(&width)),
        "{width:?}"
    );
    let ring = points(&feature(&town, "parcels", "row-1")["ring"]);
    let well = point(&feature(&town, "water", "row-1-water-1")["at"]);
    assert_eq!(locate(well, &ring), Location::Boundary);
    let found = findings(&town, true);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_lot_set_back_from_a_narrower_segment_does_not_front_it() {
    // The lot's front is at the edge of the wider segment, 10 dm past the edge of the narrower, which
    // bends away from it.
    let p = Point::new;
    let way = Way::new("way", p(0, 0))
        .straight(p(1200, 0), 78, "road")
        .curve([p(2400, -111)], 58, "road");
    let town = Town {
        ways: vec![way],
        strips: vec![Strip::new("row", "way", Side::Left, (1161, 1250), 150).lots(vec![house()])],
        ..Town::default()
    };
    let frontage = feature(&town, "parcels", "row-1")["frontage"].clone();
    let span = json!([{"along": "way-1", "side": "left", "from": 1161, "to": 1200}]);
    assert_eq!(frontage, span);
    let found = findings(&town, true);
    assert!(found.is_empty(), "{found:#?}");
}

/// Asserts that `town` validates with no findings, and gives the lots of it that are not as
/// described, with their widths.
pub(super) fn shortened_validly(town: &Town) -> Vec<(String, Option<u32>)> {
    let found = findings(town, true);
    assert!(found.is_empty(), "{found:#?}");
    let lots = town.shortened().unwrap().into_iter();
    lots.map(|lot| (lot.lot, lot.width)).collect()
}

#[test]
fn a_lot_opposite_a_wide_street_at_a_sharp_angle_is_as_clear_as_validation_needs() {
    // A street 80 dm wide ends at 25° on a lane 20 dm wide. Validation measures it to 30 dm from a
    // point 40 dm along it, which is 17 dm from the middle of the lane.
    let p = Point::new;
    let town = Town {
        junctions: vec![Junction::along("end", "lane", 500)],
        ways: vec![
            Way::new("lane", p(-500, 0)).straight(p(500, 0), 20, "road"),
            Way::new("wide", "end").straight(p(906, -423), 80, "road"),
        ],
        strips: vec![Strip::new("row", "lane", Side::Left, (300, 800), 150).lots(vec![house(); 5])],
        ..Town::default()
    };
    assert!(!shortened_validly(&town).is_empty());

    // A block of the grid cannot be made narrower.
    let mut town = sample();
    town.east_west[0].width = 20;
    town.junctions = vec![Junction::along("end", "south-street", 100)];
    town.ways = vec![Way::new("wide", "end").straight(p(1006, -423), 80, "road")];
    let error = description_error(&town);
    assert!(
        error.contains("the street `wide` runs through the block `south-west`"),
        "{error}"
    );
}

#[test]
fn a_lot_past_the_end_of_a_street_is_clear_of_one_that_forks_from_it() {
    let p = Point::new;
    let town = Town {
        junctions: vec![
            Junction::new("end", Place::Point(p(100, 0))),
            Junction::along("fork", "high", 500),
        ],
        ways: vec![
            Way::new("high", p(-500, 0)).straight("end", 20, "road"),
            Way::new("cross", "end").straight(p(100, 500), 20, "road"),
            Way::new("own", "fork").straight(p(1000, -176), 80, "road"),
        ],
        strips: vec![Strip::new("row", "cross", Side::Right, (5, 305), 150).lots(vec![house(); 3])],
        ..Town::default()
    };
    let shortened = shortened_validly(&town);
    assert_eq!(shortened.len(), 1);
    assert_eq!(shortened[0].0, "row-1");
}

#[test]
fn a_duplicate_identifier_is_refused_though_its_lot_is_left_out() {
    let mut town = meeting();
    assert_eq!(town.shortened().unwrap()[0].lot, "corner");
    town.strips[1].lots[4] = house().id("corner");
    let error = town.build().unwrap_err();
    assert!(
        matches!(&error, Error::Save(SaveError::Duplicate(id)) if id.as_str() == "corner"),
        "{error}"
    );
}

#[test]
fn a_street_whose_edge_is_beyond_the_coordinate_limit_is_refused() {
    let town = |x| {
        let p = Point::new;
        Town {
            ways: vec![Way::new("way", p(x, 0)).straight(p(x, 1000), 100, "road")],
            ..Town::default()
        }
    };
    town(COORD_LIMIT - 50).build().unwrap();
    let error = description_error(&town(COORD_LIMIT - 49));
    assert!(
        error.contains("the street `way` lies beyond the coordinate limit"),
        "{error}"
    );
}

/// A street along the x axis with the lot `lot`, 90 dm deep to its south, from `from` to `to` along
/// it, and a lane 40 dm wide from the south that ends at each of the distances `lanes`.
pub(super) fn between_lanes(lot: Lot, along: (u32, u32), lanes: &[u32]) -> Town {
    let p = Point::new;
    let mut town = Town {
        ways: vec![Way::new("way", p(0, 0)).straight(p(1000, 0), 60, "road")],
        strips: vec![Strip::new("row", "way", Side::Right, along, 200).lots(vec![lot])],
        ..Town::default()
    };
    for &at in lanes {
        let end = format!("end-{at}");
        town.junctions
            .push(Junction::along(end.as_str(), "way", at));
        let start = p(i32::try_from(at).unwrap(), -500);
        town.ways
            .push(Way::new(format!("lane-{at}"), start).straight(end.as_str(), 40, "road"));
    }
    town
}

#[test]
fn a_lot_narrowed_on_both_sides_holds_its_dwellings() {
    let lot = |area| {
        let dwelling = Dwelling::new("floor", FloorArea::SquareMetres(area));
        Lot::new().building(Building::new("house", 600).depth(90).dwelling(dwelling))
    };
    let town = |area| between_lanes(lot(area), (400, 600), &[400, 600]);
    assert_eq!(
        shortened_validly(&town(60)),
        [("row-1".to_owned(), Some(160))]
    );
    // The middle of the lot holds 144 m² on each storey, and the whole of it 180.
    assert_eq!(shortened_validly(&town(144))[0].1, Some(160));
    assert!(description_error(&town(145)).contains("has no room"));
}

#[test]
fn a_point_keeps_its_place_when_its_lot_loses_its_start() {
    let well = |along| Water::new("well", Spot { along, back: 50 });
    let lot = Lot::new().water(well(50)).water(well(10)).water(well(95));
    let whole = between_lanes(lot.clone(), (380, 480), &[]);
    let town = between_lanes(lot, (380, 480), &[400]);
    assert_eq!(shortened_validly(&town), [("row-1".to_owned(), Some(60))]);
    let at =
        |town: &Town, n: u32| feature(town, "water", &format!("row-1-water-{n}"))["at"].clone();
    for (n, place) in [(1, 430), (3, 475)] {
        assert_eq!(at(&town, n), json!([place, -80]));
        assert_eq!(at(&whole, n), json!([place, -80]));
    }
    // The second is at the new edge.
    assert_eq!(at(&town, 2), json!([420, -80]));
}

#[test]
fn lots_outside_a_bend_are_clear_of_a_lane_that_cuts_it_off() {
    let p = Point::new;
    let mut town = Town {
        ways: vec![
            Way::new("bend", p(0, 0))
                .straight(p(500, 0), 40, "road")
                .straight(p(500, 500), 40, "road"),
        ],
        strips: vec![Strip::new("row", "bend", Side::Right, (50, 450), 150).lots(vec![house(); 4])],
        ..Town::default()
    };
    assert_eq!(shortened_validly(&town), []);
    town.junctions = vec![
        Junction::along("start", "bend", 250),
        Junction::along("end", "bend", 750),
    ];
    town.ways
        .push(Way::new("cut", "start").straight("end", 100, "road"));
    assert_eq!(shortened_validly(&town), []);
}

#[test]
fn a_lot_stays_clear_of_its_own_street_where_a_junction_is_rounded() {
    // Lots in the corner of a sharp bend, the first of which is narrowed until it is only just clear
    // of the street before the bend, with a junction at each of several points on that stretch.
    let p = Point::new;
    let mut built = 0;
    for x in 260..320 {
        for offset in [150, 217, 283, 351] {
            let town = Town {
                junctions: vec![Junction::along("extra", "way", offset)],
                ways: vec![
                    Way::new("way", p(x, -501))
                        .straight(p(0, 0), 60, "road")
                        .straight(p(800, 1), 60, "road"),
                ],
                strips: vec![
                    Strip::new("row", "way", Side::Right, (700, 1200), 250).lots(vec![house(); 5]),
                ],
                ..Town::default()
            };
            let shortened = shortened_validly(&town);
            built += u32::from(shortened.iter().any(|(_, width)| width.is_some()));
        }
    }
    assert!(built >= 100, "only {built} were narrowed");
}

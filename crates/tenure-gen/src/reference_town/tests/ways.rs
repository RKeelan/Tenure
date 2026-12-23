//! Tests of streets off the grid and the strips of lots along them.

use serde_json::{Value, json};
use tenure_core::finding::Severity;
use tenure_core::geom::Point;
use tenure_core::layers::position::Side;
use tenure_core::random::{Purpose, Seed, Stream};

use super::*;

/// A house 9 m deep, on a lot of its own.
fn house() -> Lot {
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
    let (mut at, mut heading) = (way.start, None);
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
fn feature(town: &Town, layer: &str, id: &str) -> Value {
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
            Box::new(move |t| course(t, Course::Straight(p(400, 0)))),
        ),
        (
            "curves over more than 10000 dm after its point 2",
            Box::new(move |t| course(t, Course::Curve(vec![p(20_000, 0)]))),
        ),
        (
            "beyond the coordinate limit",
            Box::new(move |t| course(t, Course::Straight(p(i32::MAX, 0)))),
        ),
        (
            "has the work `paving` on its segment 4",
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
        (
            "different widths",
            Box::new(|t| t.ways[0].stretches[1].width = 80),
        ),
        ("a row with no lots", Box::new(|t| t.strips[0].lots.clear())),
        (
            "the strips `north` and `south` overlap",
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
            "the streets `bend` and `lane` are both off the grid",
            Box::new(move |t| t.ways.push(Way::new("lane", p(0, 900)))),
        ),
        (
            "a grid and the street `bend`",
            Box::new(|t| t.north_south = sample().north_south),
        ),
        (
            "turns by more than a right angle where its curve after the point 2",
            Box::new(move |t| course(t, Course::Curve(vec![p(300, 100)]))),
        ),
        (
            "a district or a wall, but no grid",
            Box::new(|t| t.district = Some("town".into())),
        ),
        ("outside the grid", Box::new(|t| t.blocks = sample().blocks)),
    ];
    assert_refused(&curved(), cases);
    let mut town = sample();
    set_lots(&mut town, vec![Lot::new().depth(100)]);
    assert!(description_error(&town).contains("has a depth of its own"));
}

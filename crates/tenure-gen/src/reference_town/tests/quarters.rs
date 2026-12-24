//! Tests of quarters, whose blocks share out one list of lots, and of sloped grids.

use std::collections::BTreeMap;
use std::time::Instant;

use serde_json::{Value, json};
use tenure_core::geom::{Location, Point, locate};

use super::ways::{feature, features, house, point};
use super::*;

/// A road 6 m wide.
fn road(id: &str, at: i32) -> Street {
    Street::new(id, at, 60, "road")
}

/// A grid at a slope of 8 to 1, of three columns and two rows of blocks about 64 m by 54 m.
fn grid() -> SlopedGrid {
    SlopedGrid::new(Point::new(0, 0), (8, 1))
        .north([
            road("first", 0),
            road("second", 700),
            road("third", 1400),
            road("fourth", 2100),
        ])
        .east([
            road("south", 0),
            Street::new("middle", 600, 100, "road").name("Middle Street"),
            road("north", 1200),
        ])
}

/// The town of `grid` and nothing else, with the quarter `quarter` on its blocks.
fn town(grid: &SlopedGrid, quarter: Quarter) -> Town {
    let parts = grid.lay().unwrap();
    Town {
        ways: parts.ways,
        junctions: parts.junctions,
        quarters: vec![quarter.blocks(parts.blocks)],
        ..Town::default()
    }
}

/// A lot `width` by `depth`, with a house.
fn lot(width: u32, depth: u32) -> Lot {
    house().width(width).depth(depth)
}

/// A list of lots of five kinds that the blocks of [`grid`] have room for.
fn quarter() -> Quarter {
    Quarter::new("new-town")
        .lots("house", 48, lot(80, 180))
        .lots("shop", 12, lot(50, 120))
        .lots_in("inn", 2, lot(140, 200), In::Street("middle".into()))
        .lots_in("bakehouse", 1, lot(100, 200), In::Block("3-2".into()))
        .lots_in(
            "chapel",
            1,
            lot(120, 200).id("saint-anne").name("Saint Anne"),
            In::Place(Point::new(1000, 230)),
        )
        .open(Lot::new().ground("market-place"))
}

/// The parcels of `town`, by identifier.
fn parcels(town: &Town) -> BTreeMap<String, Value> {
    let parcels = features(&town.build().unwrap(), "parcels");
    let id = |parcel: &Value| parcel["id"].as_str().unwrap().to_owned();
    parcels.into_iter().map(|p| (id(&p), p)).collect()
}

/// The kind of the lot of the quarter `new-town` with the identifier `id`.
fn kind(id: &str) -> &str {
    let mut parts = id.rsplit('-').skip(1);
    parts.next().unwrap()
}

#[test]
fn a_quarter_has_every_lot_of_its_list_once() {
    let town = town(&grid(), quarter());
    let findings = validate(&town_layers(&town), None);
    assert!(findings.is_empty(), "{findings:#?}");
    let parcels = parcels(&town);
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for id in parcels.keys().filter(|id| kind(id) != "open") {
        *counts.entry(kind(id)).or_default() += 1;
    }
    let expected = [
        ("bakehouse", 1),
        ("house", 48),
        ("inn", 2),
        ("saint", 1),
        ("shop", 12),
    ];
    assert_eq!(counts, BTreeMap::from(expected));

    // Each is where it has to be.
    assert_eq!(
        parcels["new-town-3-2-bakehouse-1"]["city_block"],
        json!("new-town-3-2")
    );
    for (_, inn) in parcels.iter().filter(|(id, _)| kind(id) == "inn") {
        let mut fronts = inn["frontage"].as_array().unwrap().iter();
        let along = |front: &Value| front["along"].as_str().unwrap().starts_with("middle-");
        assert!(fronts.any(along), "{inn}");
    }
    let ring = parcels["saint-anne"]["ring"].as_array().unwrap();
    let ring: Vec<Point> = ring.iter().map(point).collect();
    assert_ne!(locate(Point::new(1000, 230), &ring), Location::Outside);
    assert_eq!(
        feature(&town, "names", "saint-anne-name")["name"],
        "Saint Anne"
    );
}

#[test]
fn the_reports_of_a_quarter_say_what_each_block_was_given() {
    let town = town(&grid(), quarter());
    let reports = town.quarter_reports().unwrap();
    let blocks: Vec<&str> = reports.iter().map(|report| report.block.as_str()).collect();
    let expected = ["1-1", "1-2", "2-1", "2-2", "3-1", "3-2"].map(|n| format!("new-town-{n}"));
    assert_eq!(blocks, expected);
    let parcels = parcels(&town);
    for report in &reports {
        assert_eq!(report.quarter, "new-town");
        let lots: usize = report.lots.iter().map(|(_, count)| count).sum();
        let block = parcels
            .values()
            .filter(|p| p["city_block"] == json!(report.block));
        assert_eq!(lots + report.open, block.count(), "{report:?}");
        assert!(
            report.filler == 0 && report.gaps < report.frontage,
            "{report:?}"
        );
        // No block has more than its share of a kind, but for a lot or so.
        for (kind, most) in [("house", 10), ("shop", 4)] {
            let count = report.lots.iter().find(|(of, _)| of == kind);
            assert!(
                count.is_some_and(|&(_, count)| 0 < count && count <= most),
                "{report:?}"
            );
        }
    }
    // Shops have other lots between them.
    let shops = parcels
        .iter()
        .filter(|(id, _)| id.starts_with("new-town-1-1-shop-"));
    let corners: Vec<&Value> = shops
        .flat_map(|(_, shop)| shop["ring"].as_array().unwrap())
        .collect();
    let is_shared = |n: usize| corners[..n].contains(&corners[n]);
    assert!(corners.len() > 4 && !(0..corners.len()).any(is_shared));
}

#[test]
fn a_quarter_is_the_same_each_time_and_another_with_another_seed() {
    let first = town(&grid(), quarter()).build().unwrap();
    assert_eq!(first, town(&grid(), quarter()).build().unwrap());
    assert_ne!(first, town(&grid(), quarter().seed(1)).build().unwrap());
}

#[test]
fn a_filler_takes_the_frontage_that_the_list_leaves() {
    let few = || Quarter::new("new-town").lots("house", 12, lot(80, 180));
    let bare = town(&grid(), few()).quarter_reports().unwrap();
    let filled = town(
        &grid(),
        few().filler("garden", Lot::new().width(120).depth(180)),
    );
    let findings = validate(&town_layers(&filled), None);
    assert!(findings.is_empty(), "{findings:#?}");
    let reports = filled.quarter_reports().unwrap();
    for (bare, filled) in bare.iter().zip(&reports) {
        assert_eq!(bare.lots, filled.lots);
        assert!(bare.filler == 0 && filled.filler > 4, "{filled:?}");
        assert!(4 * filled.gaps < bare.gaps, "{bare:?} {filled:?}");
    }
    let gardens: usize = reports.iter().map(|report| report.filler).sum();
    let parcels = parcels(&filled);
    assert_eq!(
        parcels.keys().filter(|id| kind(id) == "garden").count(),
        gardens
    );
}

/// The town of the southern blocks of [`grid`], as many as `count` of them, with the quarter `quarter`.
fn south(count: usize, quarter: Quarter) -> Town {
    let mut town = town(&grid(), quarter);
    let blocks = &mut town.quarters[0].blocks;
    blocks.retain(|block| block.id.ends_with("-1"));
    blocks.truncate(count);
    town
}

/// The number of lots that there is no room for, by kind, as the message of the error of `town` says.
fn missing(town: &Town) -> Vec<(String, usize)> {
    let message = description_error(town);
    let rest = message.split_once(" has no room for ").unwrap().1;
    let lots = rest.split_once(", which need").unwrap().0.split(", ");
    let lots = lots.filter_map(|lot| lot.split_once(" `"));
    let lots =
        lots.filter_map(|(count, kind)| Some((kind.split('`').next()?, count.parse().ok()?)));
    lots.map(|(kind, count)| (kind.to_owned(), count)).collect()
}

/// Where a chapel fronts the first street, in the middle of its side of the first block.
const BY_FIRST: Point = Point::new(22, 305);

#[test]
fn a_refused_quarter_names_the_lots_that_are_left_when_every_block_is_cut() {
    // The chapel has its place, and there are too many houses for the rest of the block.
    let chapel = |width| (lot(width, 180), In::Place(Point::new(300, 80)));
    let with = |houses, (lot_of, place)| {
        let quarter = Quarter::new("new-town").lots("house", houses, lot(80, 180));
        south(1, quarter.lots_in("chapel", 1, lot_of, place))
    };
    let lots = missing(&with(30, chapel(120)));
    let [(kind, count)] = &lots[..] else {
        panic!("{lots:?}")
    };
    assert_eq!(kind, "house");
    // The rest fit, and nearly all of them had to go.
    assert!((8..=16).contains(count), "{count}");
    with(30 - count, chapel(120)).build().unwrap();
    // It has no place itself, and the houses do.
    let lots = missing(&with(12, chapel(5000)));
    assert_eq!(lots, [("chapel".to_owned(), 1)]);
}

#[test]
fn lots_along_a_street_are_made_narrower_to_fit_it() {
    // Each block has 640 dm of the street, which five of these have to be a sixth narrower for.
    let inns = |count| {
        let street = In::Street("south".into());
        south(
            3,
            Quarter::new("new-town").lots_in("inn", count, lot(150, 200), street),
        )
    };
    let reports = inns(15).quarter_reports().unwrap();
    assert!(
        reports
            .iter()
            .all(|report| report.lots == [("inn".to_owned(), 5)])
    );
    assert_eq!(missing(&inns(20)), [("inn".to_owned(), 5)]);
}

#[test]
fn other_lots_make_way_for_those_that_have_to_be_in_a_block() {
    // The other blocks have room for the houses that the first gives up, and only it is along the first
    // street. The rows along the other streets come before that one, and take the ground at its corners.
    let houses = || Quarter::new("new-town").lots("house", 40, lot(80, 180));
    let street = In::Street("first".into());
    let baker = houses().lots_in("bakehouse", 3, lot(100, 180), street);
    let chapel = houses().lots_in("chapel", 1, lot(300, 180), In::Place(BY_FIRST));
    for (quarter, kind, count) in [(baker, "bakehouse", 3), (chapel, "chapel", 1)] {
        let reports = south(3, quarter).quarter_reports().unwrap();
        assert!(
            reports[0].lots.contains(&(kind.to_owned(), count)),
            "{reports:?}"
        );
        let houses = reports.iter().flat_map(|report| &report.lots);
        let houses = houses.filter(|(kind, _)| kind == "house");
        assert_eq!(houses.map(|(_, count)| count).sum::<usize>(), 40);
    }
}

#[test]
fn a_filler_of_any_width_fills_a_block() {
    for width in [60, 75, 90, 110, 130, 150, 180, 400] {
        let quarter = Quarter::new("new-town").lots("house", 3, lot(80, 180));
        let filler = Lot::new().width(width).depth(180);
        let mut town = south(1, quarter.filler("garden", filler));
        // A street meets the southern one in the middle of the block's side, which is one gap all the same.
        town.junctions.push(Junction::along("stop", "south", 350));
        town.ways
            .push(Way::new("lane", "stop").straight(Point::new(400, -400), 40, "road"));
        let reports = town.quarter_reports().unwrap();
        assert!(
            3 * reports[0].gaps < reports[0].frontage,
            "{width}: {reports:?}"
        );
    }
}

#[test]
fn a_quarter_with_no_room_for_its_lots_says_which_and_how_much_they_need() {
    let mut full = town(&grid(), quarter());
    full.quarters[0].lots[0].count = 400;
    let message = description_error(&full);
    let start = "the quarter `new-town` has no room for ";
    let rest = message
        .strip_prefix(start)
        .unwrap_or_else(|| panic!("{message}"));
    let (count, rest) = rest.split_once(" `house`").unwrap();
    let count: u32 = count.parse().unwrap();
    assert!((200..352).contains(&count), "{message}");
    assert!(rest.contains("dm of frontage, and has "), "{message}");
}

#[test]
fn quarters_that_cannot_be_laid_out_are_refused() {
    let place = |t: &mut Town, place| t.quarters[0].lots[1].place = place;
    let cases: Vec<(&str, Change)> = vec![
        ("has no blocks", Box::new(|t| t.quarters[0].blocks.clear())),
        (
            "`new-town-1-1` is not around a point in a block between streets",
            Box::new(|t| t.quarters[0].blocks[0].inside = Point::new(-900, 0)),
        ),
        (
            "has one block as both `1-1` and `again`",
            Box::new(|t| {
                let inside = t.quarters[0].blocks[0].inside;
                t.quarters[0] = t.quarters[0].clone().block("again", inside);
            }),
        ),
        (
            "has open ground with an identifier, a width or a depth",
            Box::new(|t| t.quarters[0].open.width = Some(80)),
        ),
        (
            "has `house` lots that all have one identifier",
            Box::new(|t| t.quarters[0].lots[0].lot.id = Some("house".into())),
        ),
        (
            "has `house` lots that are not at least 30 dm wide and deep",
            Box::new(|t| t.quarters[0].lots[0].lot.width = None),
        ),
        (
            "has `shop` lots in the block `9-9`, which is not one of its own",
            Box::new(move |t| place(t, In::Block("9-9".into()))),
        ),
        (
            "has no block along the street `high-street`",
            Box::new(move |t| place(t, In::Street("high-street".into()))),
        ),
        (
            "has `shop` lots that are all at one place",
            Box::new(move |t| place(t, In::Place(Point::new(1000, 230)))),
        ),
        (
            "has `chapel` lots at a place in none of its blocks",
            Box::new(|t| t.quarters[0].lots[4].place = In::Place(Point::new(-900, 0))),
        ),
        (
            "has `open` lots whose name open ground has",
            Box::new(|t| t.quarters[0].lots[0].kind = "open".into()),
        ),
        (
            "has `open` lots whose name open ground has",
            Box::new(|t| {
                t.quarters[0] = t.quarters[0].clone().filler("open", Lot::new().width(80));
            }),
        ),
        (
            "has filler with an identifier",
            Box::new(|t| {
                let garden = Lot::new().id("garden").width(80);
                t.quarters[0] = t.quarters[0].clone().filler("garden", garden);
            }),
        ),
        (
            "has `garden` lots that are not at least 30 dm wide and deep",
            Box::new(|t| t.quarters[0] = t.quarters[0].clone().filler("garden", Lot::new())),
        ),
        // A lot of the list has all its buildings.
        (
            "has a `house` lot with no room for its building `new-town-1-1-house-",
            Box::new(|t| {
                let far = Building::new("barn", 300).along(20).width(40).back(1500);
                let lots = &mut t.quarters[0].lots[0];
                let house = Building::new("house", 600).depth(90);
                lots.lot.buildings = vec![house, far.depth(40)];
            }),
        ),
        // The lots that have to be in one block can be too many for it.
        (
            "`bakehouse` in the block `3-2`, which need",
            Box::new(|t| t.quarters[0].lots[3].count = 60),
        ),
        (
            "`inn` along `middle`",
            Box::new(|t| t.quarters[0].lots[2].count = 60),
        ),
        (
            "1 `chapel` at (1000, 230), which need",
            Box::new(|t| t.quarters[0].lots[4].lot.width = Some(5000)),
        ),
    ];
    assert_refused(&town(&grid(), quarter()), cases);
}

#[test]
fn a_block_that_a_quarter_has_can_be_given_no_lots() {
    let one = Quarter::new("new-town").lots_in("house", 1, lot(80, 180), In::Block("1-1".into()));
    let reports = town(&grid(), one).quarter_reports().unwrap();
    assert_eq!(reports[0].lots, [("house".to_owned(), 1)]);
    assert!(
        reports[1..]
            .iter()
            .all(|report| report.lots.is_empty() && report.open > 0)
    );
}

#[test]
fn the_streets_of_a_sloped_grid_cross_on_their_lines() {
    let parts = grid().lay().unwrap();
    let names: Vec<&str> = parts.ways.iter().map(|way| way.id.as_str()).collect();
    assert_eq!(
        names,
        [
            "first", "second", "third", "fourth", "south", "middle", "north"
        ]
    );
    assert_eq!((parts.junctions.len(), parts.blocks.len()), (12, 6));
    let at = |id: &str| {
        let junction = parts
            .junctions
            .iter()
            .find(|junction| junction.id == id)
            .unwrap();
        let Place::Point(at) = junction.place else {
            panic!()
        };
        (at.x, at.y)
    };
    // 700 dm is 87 steps of the slope, of 8.06 dm each, and 600 dm is 74.
    assert_eq!(at("first-x-south"), (0, 0));
    assert_eq!(at("second-x-south"), (87 * 8, 87));
    assert_eq!(at("second-x-middle"), (87 * 8 - 74, 87 + 74 * 8));
    let middle = &parts.ways[5];
    assert_eq!(middle.name.as_deref(), Some("Middle Street"));
    assert_eq!(
        (middle.stretches.len(), middle.stretches[0].width),
        (3, 100)
    );
}

#[test]
fn a_block_of_a_sloped_grid_is_found_between_streets_of_any_width() {
    let grid = SlopedGrid::new(Point::new(0, 0), (1, 0))
        .north([
            Street::new("wide", 0, 300, "road"),
            Street::new("lane", 290, 40, "road"),
        ])
        .east([road("south", 0), road("north", 600)]);
    assert_eq!(grid.lay().unwrap().blocks[0].inside, Point::new(210, 300));
    let quarter = Quarter::new("new-town").lots("house", 2, lot(80, 100));
    town(&grid, quarter).build().unwrap();
}

#[test]
fn a_sloped_grid_keeps_the_blocks_that_are_inside_its_outline() {
    let p = Point::new;
    // The north-eastern block is not wholly inside, and the last street is shorter for it.
    let outline = vec![
        p(-400, -100),
        p(2300, 200),
        p(2200, 900),
        p(1200, 1700),
        p(-400, 1500),
    ];
    let grid = grid().within(outline);
    let parts = grid.lay().unwrap();
    let names: Vec<&str> = parts.blocks.iter().map(|block| block.id.as_str()).collect();
    assert_eq!(names, ["1-1", "1-2", "2-1", "2-2", "3-1"]);
    let long = |id: &str| {
        parts
            .ways
            .iter()
            .find(|way| way.id == id)
            .unwrap()
            .stretches
            .len()
    };
    assert_eq!((long("third"), long("fourth"), long("north")), (2, 1, 2));
    assert!(
        parts
            .junctions
            .iter()
            .all(|junction| junction.id != "fourth-x-north")
    );
}

#[test]
fn a_street_of_a_sloped_grid_goes_on_to_a_junction_outside_it() {
    let grid =
        grid()
            .meets("middle", StreetEnd::Start, "gate")
            .meets("middle", StreetEnd::End, "mill");
    let with_ends = |gate: Point| {
        let mut town = town(&grid, quarter());
        let ends = [("gate", gate), ("mill", Point::new(2700, 800))];
        let ends = ends.map(|(id, at)| Junction::new(id, Place::Point(at)));
        town.junctions.extend(ends);
        town
    };
    let town = with_ends(Point::new(-600, 560));
    let findings = validate(&town_layers(&town), None);
    assert!(findings.is_empty(), "{findings:#?}");
    assert_eq!(
        feature(&town, "street-segments", "middle-1")["from"],
        json!("gate")
    );
    assert_eq!(
        feature(&town, "street-segments", "middle-5")["to"],
        json!("mill")
    );
    // The last piece follows the rules of any street.
    let across = description_error(&with_ends(Point::new(300, -300)));
    assert!(
        across.contains("`middle`") && across.contains("`south`"),
        "{across}"
    );
}

#[test]
fn sloped_grids_that_cannot_be_laid_out_are_refused() {
    type Grid = Box<dyn Fn(SlopedGrid) -> SlopedGrid>;
    let p = Point::new;
    let cases: Vec<(&str, Grid)> = vec![
        (
            "no direction",
            Box::new(|g| SlopedGrid { slope: (0, 0), ..g }),
        ),
        (
            "fewer than two streets running north",
            Box::new(|g| SlopedGrid { north: vec![], ..g }),
        ),
        (
            "`north` and `late` of the sloped grid are not in order",
            Box::new(|g| g.east([road("late", 1230)])),
        ),
        (
            "not a simple ring, counter-clockwise",
            Box::new(move |g| g.within(vec![p(0, 0), p(0, 900), p(900, 0)])),
        ),
        (
            "no block inside its outline",
            Box::new(move |g| g.within(vec![p(0, 0), p(900, 0), p(0, 900)])),
        ),
        // The outline comes in from the south as far as the middle street.
        (
            "the street `south` of the sloped grid is in two parts",
            Box::new(move |g| {
                g.within(vec![
                    p(-400, -100),
                    p(1000, 0),
                    p(1000, 500),
                    p(1100, 500),
                    p(1100, 0),
                    p(2300, 200),
                    p(2300, 1700),
                    p(-400, 1500),
                ])
            }),
        ),
        (
            "`east`, which meets `gate`, is not one of the sloped grid",
            Box::new(|g| g.meets("east", StreetEnd::End, "gate")),
        ),
        (
            "the street `south` of the sloped grid goes on to two junctions from one end",
            Box::new(|g| {
                let once = g.meets("south", StreetEnd::End, "gate");
                once.meets("south", StreetEnd::End, "mill")
            }),
        ),
        (
            "beyond the coordinate limit",
            Box::new(|g| SlopedGrid {
                origin: Point::new(i32::MAX - 500, 0),
                ..g
            }),
        ),
    ];
    for (expected, change) in cases {
        let error = change(grid()).lay().unwrap_err().to_string();
        assert!(
            error.contains(expected),
            "`{error}` does not say `{expected}`"
        );
    }
}

/// A quarter of `columns` by `rows` blocks of about 60 m by 40 m, with `count` lots.
fn large(columns: i32, rows: i32, count: usize) -> Town {
    let streets = |of: &str, count: i32, apart: i32| {
        let street = |n: i32| road(&format!("{of}-{n}"), n * apart);
        (0..=count).map(street).collect::<Vec<_>>()
    };
    let grid = SlopedGrid::new(Point::new(0, 0), (8, 1))
        .north(streets("north", columns, 660))
        .east(streets("east", rows, 460));
    let quarter = Quarter::new("new-town")
        .lots("house", count * 6 / 10, lot(80, 170))
        .lots("shop", count * 3 / 10, lot(60, 150))
        .lots("workshop", count / 10, lot(120, 180))
        .filler("garden", Lot::new().width(80).depth(170));
    town(&grid, quarter)
}

/// Lays `town` out, and says how long that took.
fn assert_laid(town: &Town, count: usize) {
    let start = Instant::now();
    let reports = town.quarter_reports().unwrap();
    println!(
        "{} blocks, {count} lots: {:?}",
        reports.len(),
        start.elapsed()
    );
    let lots = reports.iter().flat_map(|report| &report.lots);
    assert_eq!(lots.map(|(_, count)| count).sum::<usize>(), count);
}

#[test]
#[ignore = "sixty blocks, for the nightly run"]
fn a_quarter_of_many_blocks_has_every_lot() {
    assert_laid(&large(10, 6, 800), 800);
}

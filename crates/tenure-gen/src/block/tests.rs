//! Tests of blocks cut into lots, and of lots divided and joined, against the checks of validation.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::document::{DocumentWriter, Feature, Id, Layer, ParsedDocument, Status};
use tenure_core::finding::Finding;
use tenure_core::geom::{
    Location, Rect, SegmentIntersection, check_ring, locate, ring_contains, segment_intersection,
    squared_distance, squared_distance_to_segment, twice_area,
};
use tenure_core::layers::cadastre::{CityBlock, CityBlockRecord, Parcel, ParcelRecord};
use tenure_core::layers::position::{Position, Span};
use tenure_core::layers::streets::{
    StreetNode, StreetNodeRecord, StreetSegment, StreetSegmentRecord,
};
use tenure_core::layers::structures::{Structure, StructureRecord};
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::random::Seed;
use tenure_core::validate::plausibility::reaches_carriageway;
use tenure_core::validate::validate;

use super::*;
use crate::line::{Step, trace};

/// Houses of two sizes.
const MIX: [Kind; 2] = [
    Kind {
        width: (50, 90),
        depth: (180, 320),
        weight: 3,
    },
    Kind {
        width: (90, 160),
        depth: (250, 400),
        weight: 1,
    },
];

fn p(x: i32, y: i32) -> Point {
    Point::new(x, y)
}

fn stream(n: u64) -> Stream {
    Stream::new(Seed(1), n, 0, Purpose(20))
}

/// Straight streets `width` wide round `corners`, one between each pair.
fn round(corners: &[(i32, i32)], width: u32) -> Vec<Street> {
    let next = corners.iter().cycle().skip(1);
    let sides = corners.iter().zip(next);
    sides
        .map(|(&(a, b), &(c, d))| Street {
            line: vec![p(a, b), p(c, d)],
            width,
        })
        .collect()
}

fn add<L: Layer>(writer: &mut DocumentWriter, id: &str, record: L::Record) {
    let feature = Feature {
        id: Id::new(id).unwrap(),
        status: Status::Canon,
        external: None,
        record,
    };
    writer.add::<L>(&feature).unwrap();
}

/// The edges of `ring`.
fn edges_of(ring: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    let next = ring.iter().cycle().skip(1);
    ring.iter().copied().zip(next.copied())
}

/// Whether `p` is within `reach` of one of `edges`.
fn is_near(p: Point, mut edges: impl Iterator<Item = (Point, Point)>, reach: u32) -> bool {
    edges.any(|(a, b)| squared_distance_to_segment(p, a, b).is_within(reach))
}

/// What is wrong with the partition `after`, which one change made from the sound partition `before`:
/// a piece that is not simple, or is not within the block, or overlaps another; land that no piece
/// has; or a block that has moved by more than a decimetre or into a street. It measures the land with
/// the checks of validation, and does not read how the pieces' edges are matched. Pieces that did not
/// change were measured against one another before.
fn unsound(before: &Partition<'_>, after: &Partition<'_>) -> Option<&'static str> {
    let is_on = |p: Point, ring: &[Point]| is_near(p, edges_of(ring), 1);
    let ring = &after.ring;
    let all: i128 = after.pieces.iter().map(|piece| twice_area(piece)).sum();
    if check_ring(ring).is_err() {
        return Some("the block is not simple");
    }
    if all != twice_area(ring) {
        return Some("the pieces do not have the area of the block");
    }
    let has_moved = *ring != before.ring;
    for (n, piece) in after.pieces.iter().enumerate() {
        // A block that has moved is measured against every piece.
        let has_changed = !before.pieces.contains(piece);
        if (has_changed || has_moved) && !ring_contains(ring, piece) {
            return Some("a piece is not within the block");
        }
        if !has_changed {
            continue;
        }
        if check_ring(piece).is_err() {
            return Some("a piece is not simple");
        }
        let mut others = after.pieces.iter().enumerate().filter(|&(m, _)| m != n);
        if others.any(|(_, other)| rings_overlap(piece, other)) {
            return Some("two pieces overlap");
        }
    }
    if has_moved {
        if !ring.iter().all(|&p| is_on(p, &after.given))
            || !after.given.iter().all(|&p| is_on(p, ring))
        {
            return Some("the block has moved by more than a decimetre");
        }
        let is_in =
            |street: &Street, ring: &[Point]| reaches_carriageway(ring, &street.line, street.width);
        let mut streets = after.streets.iter();
        if streets.any(|street| is_in(street, ring) && !is_in(street, &after.given)) {
            return Some("the block has moved into a street");
        }
    }
    None
}

/// Checks a change to a partition. Every change made in a test is checked here, whether it is kept or
/// was only tried.
pub(super) fn assert_sound(before: &Partition<'_>, after: &Partition<'_>) {
    if let Some(what) = unsound(before, after) {
        panic!("{what}: {before:?} became {after:?}");
    }
}

#[test]
fn unsound_partitions_are_found() {
    let ring = [p(0, 0), p(200, 0), p(200, 100), p(0, 100)];
    let mut whole = Partition::whole(&ring, &[]).unwrap();
    let before = whole.clone();
    whole.split(0, &[p(100, 0), p(100, 100)]).unwrap();
    assert_eq!(unsound(&before, &whole), None);
    let broken = |change: &dyn Fn(&mut Partition<'_>)| {
        let mut after = whole.clone();
        change(&mut after);
        unsound(&before, &after).unwrap()
    };
    let area = "the pieces do not have the area of the block";
    assert_eq!(broken(&|after| drop(after.pieces.pop())), area);
    let overlaps = broken(&|after| after.pieces[0] = after.pieces[1].clone());
    assert_eq!(overlaps, "two pieces overlap");
    let outside = broken(&|after| {
        for corner in &mut after.pieces[0] {
            corner.x += 500;
        }
    });
    assert_eq!(outside, "a piece is not within the block");
    let moved = broken(&|after| {
        after.pieces = vec![ring.map(|q| p(q.x + 3, q.y)).to_vec()];
        after.ring = after.pieces[0].clone();
    });
    assert_eq!(moved, "the block has moved by more than a decimetre");
}

/// The footprints of a building 9 m deep, or as deep as there is room for, on every lot of `lots` that
/// has a kind.
fn houses(lots: &[Lot]) -> Vec<Vec<Point>> {
    let lots = lots.iter().filter(|lot| lot.kind.is_some());
    lots.map(|lot| lot.footprint(90).unwrap()).collect()
}

/// A block's ring and lots, and the footprints of the buildings on them.
type Built = (Vec<Point>, Vec<Lot>, Vec<Vec<Point>>);

/// What validation finds in a city of `streets` and `blocks`. Each building is on the lot that it
/// stands within.
fn findings(streets: &[Street], blocks: &[Built]) -> Vec<Finding> {
    let mut writer = DocumentWriter::new();
    let id = |text: String| Id::new(&text).unwrap();
    let street = |n: usize| id(format!("street-{n}"));
    let mut nodes: BTreeMap<Point, String> = BTreeMap::new();
    for (n, Street { line, width }) in streets.iter().enumerate() {
        let ends = [line[0], line[line.len() - 1]].map(|end| {
            let count = nodes.len();
            let node = nodes.entry(end).or_insert_with(|| format!("node-{count}"));
            id(node.clone())
        });
        let [from, to] = ends;
        let record = StreetSegmentRecord {
            from,
            to,
            kind: id("road".into()),
            works: Vec::new(),
            rank: None,
            width: *width,
            via: line[1..line.len() - 1].to_vec(),
        };
        add::<StreetSegment>(&mut writer, &format!("street-{n}"), record);
    }
    for (&at, node) in &nodes {
        add::<StreetNode>(&mut writer, node, StreetNodeRecord { gate: None, at });
    }
    for (b, (ring, lots, houses)) in blocks.iter().enumerate() {
        let block = format!("block-{b}");
        let record = CityBlockRecord {
            generation: 0,
            ring: ring.clone(),
        };
        add::<CityBlock>(&mut writer, &block, record);
        for (n, lot) in lots.iter().enumerate() {
            let parcel = format!("{block}-{n}");
            let frontage = lot.frontage.iter().map(|frontage| Span {
                along: street(frontage.street),
                side: frontage.side,
                from: frontage.from,
                to: frontage.to,
            });
            let record = ParcelRecord {
                city_block: id(block.clone()),
                frontage: frontage.collect(),
                ring: lot.ring.clone(),
                points: Vec::new(),
            };
            add::<Parcel>(&mut writer, &parcel, record);
        }
        for (n, footprint) in houses.iter().enumerate() {
            let on = lots
                .iter()
                .position(|lot| ring_contains(&lot.ring, footprint));
            let on = on.expect("a building is on one lot");
            let lot = &lots[on];
            let entrance = lot.entrance(streets, footprint).unwrap();
            let record = StructureRecord {
                parcel: id(format!("{block}-{on}")),
                kind: id("house".into()),
                roof: None,
                wall: None,
                height: 600,
                entrances: vec![Position {
                    along: street(entrance.street),
                    side: entrance.side,
                    offset: entrance.offset,
                }],
                footprint: footprint.clone(),
            };
            add::<Structure>(&mut writer, &format!("{block}-house-{n}"), record);
        }
    }
    let mut document = ParsedDocument::from_files(writer.finish().unwrap(), &LAYERS).unwrap();
    validate(&Layers::load(&mut document).unwrap(), None)
}

/// The block round `corners`, cut, with its streets.
fn cut_round(corners: &[(i32, i32)], width: u32) -> (Vec<Street>, Cut) {
    let streets = round(corners, width);
    let enclosed = enclosed(&streets);
    assert_eq!(enclosed.blocks.len(), 1, "{enclosed:?}");
    let block = &enclosed.blocks[0];
    assert_eq!(block.streets, (0..streets.len()).collect::<Vec<_>>());
    let cut = cut(&block.ring, &streets, &MIX, &mut stream(0)).unwrap();
    let found = findings(
        &streets,
        &[(cut.ring.clone(), cut.lots.clone(), houses(&cut.lots))],
    );
    assert!(found.is_empty(), "{found:#?}");
    (streets, cut)
}

fn area(ring: &[Point]) -> i128 {
    twice_area(ring) / 2
}

#[test]
fn a_block_lies_half_a_streets_width_from_the_lines_round_it() {
    let mut streets = round(&[(0, 0), (1000, 0), (1000, 800), (0, 800)], 60);
    streets[1].width = 100;
    let found = enclosed(&streets);
    let ring = [p(30, 30), p(950, 30), p(950, 770), p(30, 770)];
    assert_eq!(area(&found.blocks[0].ring), area(&ring));
    assert!(ring.iter().all(|p| found.blocks[0].ring.contains(p)));
    assert!(found.cramped.is_empty());
}

#[test]
fn a_block_goes_round_the_end_of_a_street_inside_it() {
    let mut streets = round(&[(0, 0), (500, 0), (1000, 0), (1000, 800), (0, 800)], 60);
    streets.push(Street {
        line: vec![p(500, 0), p(500, 400)],
        width: 40,
    });
    let found = enclosed(&streets);
    assert_eq!(found.blocks.len(), 1);
    let ring = &found.blocks[0].ring;
    assert_eq!(area(ring), 940 * 740 - 40 * 390);
    for corner in [p(480, 30), p(480, 420), p(520, 420), p(520, 30)] {
        assert!(ring.contains(&corner), "{ring:?}");
    }
}

#[test]
fn streets_that_pinch_a_face_leave_a_block_on_each_side() {
    // The waist of the face is 40 dm across, between streets 60 dm wide.
    let waist = [
        (0, 0),
        (600, 380),
        (1200, 0),
        (1200, 800),
        (600, 420),
        (0, 800),
    ];
    let streets = round(&waist, 60);
    assert_eq!(enclosed(&streets).blocks.len(), 2);
    // A face with no room gives none.
    let streets = round(&[(0, 0), (1000, 0), (1000, 50), (0, 50)], 60);
    let found = enclosed(&streets);
    assert_eq!((found.blocks.len(), found.cramped.len()), (0, 1));
}

#[test]
fn a_deep_block_has_a_row_on_each_side_and_open_ground_in_the_middle() {
    let (_, cut) = cut_round(&[(0, 0), (2000, 0), (2000, 1800), (0, 1800)], 60);
    let open: Vec<&Lot> = cut.lots.iter().filter(|lot| lot.kind.is_none()).collect();
    assert_eq!(open.len(), 1);
    // It is reached by a passage 3 m wide.
    assert_eq!(open[0].frontage.len(), 1);
    assert_eq!(open[0].frontage[0].to - open[0].frontage[0].from, 30);
    assert!(3 * area(&open[0].ring) > area(&cut.ring));
    assert!(cut.reports.is_empty(), "{:?}", cut.reports);
    let fronted: BTreeSet<usize> = cut
        .lots
        .iter()
        .flat_map(|lot| lot.frontage.iter().map(|frontage| frontage.street))
        .collect();
    assert_eq!(fronted.len(), 4);
}

/// Whether the lots of `cut` that were cut from the mix all have frontage and room for a building, and
/// the streets that they front, each with the side that they are on.
fn fronted(cut: &Cut) -> BTreeSet<(usize, bool)> {
    let lots = cut.lots.iter().filter(|lot| lot.kind.is_some());
    let mut fronted = BTreeSet::new();
    for lot in lots {
        assert!(!lot.frontage.is_empty(), "{lot:?}");
        let frontage = lot.frontage.iter();
        fronted.extend(frontage.map(|on| (on.street, on.side == Side::Left)));
    }
    fronted
}

/// The one block of `streets`, cut, whose edge lies along streets all the way round.
fn cut_one(streets: &[Street], mix: &[Kind], n: u64) -> Cut {
    let found = enclosed(streets);
    assert_eq!(found.blocks.len(), 1, "{found:?}");
    let ring = &found.blocks[0].ring;
    let whole = Partition::whole(ring, streets).unwrap();
    let sides = whole.front_sides();
    assert_eq!(sides.values().flatten().count(), whole.ring.len());
    let cut = cut(ring, streets, mix, &mut stream(n)).unwrap();
    let houses = houses(&cut.lots);
    let found = findings(streets, &[(cut.ring.clone(), cut.lots.clone(), houses)]);
    assert!(found.is_empty(), "{found:#?}");
    cut
}

#[test]
fn a_side_that_runs_past_a_junction_has_a_row() {
    for (west, east) in [(60, 60), (100, 60), (20, 60)] {
        let mut streets = round(&[(0, 0), (900, 0), (2000, 0), (2000, 1800), (0, 1800)], 60);
        (streets[0].width, streets[1].width) = (west, east);
        streets.push(Street {
            line: vec![p(900, 0), p(900, -500)],
            width: 80,
        });
        let cut = cut_one(&streets, &MIX, 0);
        assert!(cut.reports.is_empty(), "{:?}", cut.reports);
        assert_eq!(fronted(&cut), (0..5).map(|n| (n, true)).collect());
    }
    // A lot across the junction has frontage on the street to each side of it.
    let streets = round(&[(0, 0), (500, 0), (1000, 0), (1000, 800), (0, 800)], 60);
    let ring = [p(450, 30), p(550, 30), p(550, 300), p(450, 300)];
    let on: Vec<(usize, u32, u32)> = lot::frontage(&ring, &streets)
        .iter()
        .map(|on| (on.street, on.from, on.to))
        .collect();
    assert_eq!(on, [(0, 450, 500), (1, 0, 50)]);
}

/// Checks that blocks with a corner turned in, and with a street that stops inside, have rows along all
/// their streets where those are as wide as each of `widths`.
fn check_corner_and_dead_end(widths: &[u32]) {
    // The corner at the middle is turned in.
    let elbow = [
        (0, 0),
        (2400, 0),
        (2400, 1200),
        (1200, 1200),
        (1200, 2400),
        (0, 2400),
    ];
    for &width in widths {
        let mut streets = round(&elbow, width);
        assert_eq!(fronted(&cut_one(&streets, &MIX, 0)).len(), 6, "{width}");
        // The streets that meet at it can have different widths.
        streets[2].width = 30;
        assert_eq!(fronted(&cut_one(&streets, &MIX, 0)).len(), 6, "{width}");
        // A street that stops inside the block has lots on both sides.
        let mut streets = round(&[(0, 0), (1500, 0), (3000, 0), (3000, 2400), (0, 2400)], 60);
        streets.push(Street {
            line: vec![p(1500, 0), p(1500, 1200)],
            width,
        });
        let fronted = fronted(&cut_one(&streets, &MIX, 0));
        assert!(fronted.contains(&(5, true)) && fronted.contains(&(5, false)));
    }
}

#[test]
fn wide_streets_have_rows_round_a_corner_and_a_dead_end() {
    check_corner_and_dead_end(&[100]);
}

#[test]
#[ignore = "streets of four widths, for the nightly run"]
fn streets_of_all_widths_have_rows_round_a_corner_and_a_dead_end() {
    check_corner_and_dead_end(&[20, 44, 60, 100]);
}

/// Checks that narrow lots on the outside of a bend all have frontage, in the blocks cut with the first
/// `count` seeds.
fn check_outside_of_bend(count: u64) {
    let narrow = [Kind {
        width: (30, 40),
        depth: (80, 120),
        weight: 1,
    }];
    for width in [40, 70, 100] {
        // The block is on the outside of the second corner of the street.
        let mut streets = round(&[(400, 900), (0, 900), (0, 0), (900, 0)], width);
        streets[3].line = vec![p(900, 0), p(900, 400), p(400, 400), p(400, 900)];
        for n in 0..count {
            let cut = cut_one(&streets, &narrow, n);
            assert_eq!(fronted(&cut).len(), 4, "{width}, {n}");
        }
    }
}

#[test]
fn narrow_lots_round_the_outside_of_a_bend_all_have_frontage() {
    check_outside_of_bend(1);
}

#[test]
#[ignore = "five seeds, for the nightly run"]
fn narrow_lots_of_many_blocks_round_the_outside_of_a_bend_all_have_frontage() {
    check_outside_of_bend(5);
}

#[test]
fn a_block_stops_at_a_wide_street_that_covers_its_edge() {
    let mut streets = round(&[(0, 0), (900, 0), (900, 900), (0, 900)], 15);
    assert_eq!(enclosed(&streets).blocks.len(), 1);
    // Half of this one is wider than the ground between it and the street beside the block.
    streets.push(Street {
        line: vec![p(-300, -20), p(1200, -20)],
        width: 100,
    });
    let found = enclosed(&streets);
    assert_eq!((found.blocks.len(), found.cramped.len()), (1, 0));
    let south = found.blocks[0].ring.iter().map(|p| p.y).min();
    assert_eq!(south, Some(30));
    streets[4].line = vec![p(-300, -60), p(1200, -60)];
    assert_eq!(enclosed(&streets).blocks.len(), 1);
}

#[test]
fn a_building_on_open_ground_is_behind_its_passage() {
    let (streets, cut) = cut_round(&[(0, 0), (2000, 0), (2000, 1800), (0, 1800)], 60);
    let open = cut.lots.iter().find(|lot| lot.kind.is_none()).unwrap();
    assert_eq!(i128::from(open.depth()), area(&open.ring).isqrt());
    for depth in [90, 200, open.depth()] {
        let hall = open.footprint(depth).unwrap();
        assert!(ring_contains(&open.ring, &hall));
        assert!(area(&hall) > 60 * 60, "{hall:?}");
        assert!(reached(open, &hall) > Some(85), "{hall:?}");
        // It is off the passage, which runs back from the street as far as the lots beside it.
        let on_street = |p: &Point| {
            streets.iter().any(|street| {
                squared_distance_to_segment(*p, street.line[0], street.line[1]).is_within(30 + 90)
            })
        };
        assert!(!hall.iter().any(on_street), "{hall:?}");
        let mut buildings = houses(&cut.lots);
        buildings.push(hall);
        let found = findings(&streets, &[(cut.ring.clone(), cut.lots.clone(), buildings)]);
        assert!(found.is_empty(), "{found:#?}");
    }
}

#[test]
fn a_row_that_starts_at_a_sharp_corner_has_lots() {
    // The corner is of 16°, and the row on the widest street starts there.
    let mut streets = round(&[(0, 0), (2400, 0), (2400, 700)], 40);
    streets[0].width = 80;
    let cut = cut_one(&streets, &MIX, 0);
    let on_widest = |lot: &&Lot| lot.kind.is_some() && lot.frontage.iter().any(|on| on.street == 0);
    let count = cut.lots.iter().filter(on_widest).count();
    assert!(count > 10, "{count}: {:?}", cut.reports);
}

#[test]
fn a_building_does_not_shut_off_the_ground_behind_a_passage() {
    let streets = round(&[(-300, -30), (500, -30), (500, 600), (-300, 600)], 60);
    let open = |ring: &[Point]| Lot::new(ring, vec![p(0, 0), p(30, 0)], &streets, None);
    let behind = |top| {
        let ring = [
            p(0, 0),
            p(30, 0),
            p(30, 200),
            p(200, 200),
            p(200, top),
            p(0, top),
        ];
        open(&ring)
    };
    assert!(behind(225).has_passage() && behind(400).has_passage());
    // There is ground 25 dm deep behind the passage, and room for a building only in the passage.
    assert_eq!(behind(225).footprint(90), None);
    let hall = behind(400).footprint(90).unwrap();
    assert!(hall.iter().all(|corner| corner.y >= 200), "{hall:?}");
    // The ground widens with no edge that faces the street.
    let funnel = open(&[
        p(0, 0),
        p(30, 0),
        p(30, 100),
        p(130, 400),
        p(-100, 400),
        p(0, 100),
    ]);
    assert!(funnel.has_passage() && funnel.footprint(90).is_none());
    // A narrow lot that is as wide all the way back is no passage.
    let narrow = open(&[p(0, 0), p(30, 0), p(30, 200), p(0, 200)]);
    assert!(!narrow.has_passage() && narrow.footprint(90).is_some());
}

#[test]
fn a_side_without_a_row_is_reported() {
    // The rows along the long sides take the whole of the short ones.
    let (_, cut) = cut_round(&[(0, 0), (1500, 0), (1500, 560), (0, 560)], 60);
    let without: Vec<Point> = cut
        .reports
        .iter()
        .filter(|report| report.what == What::NoRow)
        .map(|report| report.at)
        .collect();
    assert_eq!(without.len(), 2);
    assert!(without.contains(&p(1470, 30)) && without.contains(&p(30, 530)));
}

#[test]
fn rows_meet_back_to_back_and_a_shallow_block_has_lots_from_street_to_street() {
    let through = |cut: &Cut| {
        let lots = cut.lots.iter();
        lots.filter(|lot| lot.frontage.len() > 1).count()
    };
    let (_, back_to_back) = cut_round(&[(0, 0), (1500, 0), (1500, 560), (0, 560)], 60);
    assert!(back_to_back.lots.iter().all(|lot| lot.kind.is_some()));
    // Only the lots at the corners front two streets.
    assert_eq!(through(&back_to_back), 4);
    let (_, shallow) = cut_round(&[(0, 0), (1500, 0), (1500, 170), (0, 170)], 60);
    assert_eq!(through(&shallow), shallow.lots.len());
    assert!(shallow.lots.len() > 8);
}

#[test]
fn the_corner_belongs_to_the_row_on_the_wider_street() {
    let mut streets = round(&[(0, 0), (900, 0), (900, 1500), (0, 1500)], 60);
    streets[0].width = 100;
    let block = &enclosed(&streets).blocks[0];
    let cut = cut(&block.ring, &streets, &MIX, &mut stream(3)).unwrap();
    let corner = p(870, 50);
    let lot = cut.lots.iter().find(|lot| lot.ring.contains(&corner));
    let footprint = lot.unwrap().footprint(90).unwrap();
    // The building at the corner stands along the wide street, 9 m deep.
    let top = footprint.iter().map(|p| p.y).max().unwrap();
    assert!(footprint.contains(&corner) && top == 140, "{footprint:?}");
}

#[test]
fn neighbouring_buildings_share_a_line_whatever_their_depths() {
    let (_, cut) = cut_round(&[(0, 0), (1500, 380), (1320, 1010), (-180, 700)], 60);
    let mut shared = 0;
    for (n, a) in cut.lots.iter().enumerate() {
        for b in cut.lots[n + 1..].iter().filter(|b| b.kind.is_some()) {
            let (Some(a), Some(b)) = (a.footprint(120), b.footprint(70)) else {
                continue;
            };
            let edges = |ring: &[Point]| [(ring[1], ring[2]), (ring[3], ring[0])];
            shared += edges(&a)
                .iter()
                .flat_map(|&a| edges(&b).map(|b| (a, b)))
                .filter(|&((a, b), (c, d))| {
                    segment_intersection(a, b, c, d) == SegmentIntersection::Overlapping
                })
                .count();
        }
    }
    assert!(shared > 10, "{shared}");
}

/// The share, in hundredths, of the ground of `lot` within reach of its front that is still within reach
/// when `building` stands there. It is measured at points 1 m apart, without those less than 1 m from
/// the building, and is `None` if the front is too narrow for any of them to be reached.
fn reached(lot: &Lot, building: &[Point]) -> Option<usize> {
    let ring = &lot.ring;
    let bounds = Rect::of_points(ring)?;
    let (min, max) = (bounds.min(), bounds.max());
    let ground: BTreeSet<Point> = (min.x..=max.x)
        .step_by(10)
        .flat_map(|x| (min.y..=max.y).step_by(10).map(move |y| p(x, y)))
        .filter(|&p| locate(p, ring) == Location::Inside)
        .collect();
    let front = || lot.front.windows(2).map(|w| (w[0], w[1]));
    let within_reach = |mut free: BTreeSet<Point>| {
        let is_at_front = |q: &Point| is_near(*q, front(), 15);
        let mut next: Vec<Point> = free.iter().copied().filter(is_at_front).collect();
        let mut found = BTreeSet::new();
        while let Some(at) = next.pop() {
            if free.remove(&at) {
                found.insert(at);
                let beside = [-10, 0, 10].map(|x| [-10, 0, 10].map(|y| p(at.x + x, at.y + y)));
                next.extend(beside.as_flattened());
            }
        }
        found
    };
    let mut open = within_reach(ground);
    open.retain(|&p| {
        locate(p, building) == Location::Outside && !is_near(p, edges_of(building), 9)
    });
    let count = open.len();
    (100 * within_reach(open).len()).checked_div(count)
}

#[test]
fn a_building_leaves_a_way_out_of_the_passage() {
    let streets = round(&[(-900, -30), (900, -30), (900, 1200), (-900, 1200)], 60);
    // The lots on either side of the passage are as deep as it is long, and the next one is deeper.
    let ring = [
        p(0, 0),
        p(30, 0),
        p(30, 300),
        p(130, 300),
        p(130, 360),
        p(400, 360),
        p(400, 800),
        p(-300, 800),
        p(-300, 300),
        p(0, 300),
    ];
    let open = Lot::new(&ring, vec![p(0, 0), p(30, 0)], &streets, None);
    assert!(open.has_passage());
    for depth in [60, 90, 200, open.depth()] {
        let hall = open.footprint(depth).unwrap();
        assert!(reached(&open, &hall) > Some(85), "{depth}: {hall:?}");
    }
    // Only a building shallower than was asked for leaves a way to the ends of a long, shallow middle.
    let long = [
        p(0, 0),
        p(30, 0),
        p(30, 200),
        p(1000, 200),
        p(1000, 310),
        p(0, 310),
    ];
    let long = Lot::new(&long, vec![p(0, 0), p(30, 0)], &streets, None);
    let hall = long.footprint(90).unwrap();
    assert!(reached(&long, &hall) > Some(85), "{hall:?}");
}

#[test]
fn a_building_does_not_shut_off_the_ground_beside_it() {
    let streets = round(&[(-900, -30), (900, -30), (900, 1200), (-900, 1200)], 60);
    // The ground behind the passage is 10 m square, and a hall 9 m deep leaves 3 m beside it that is
    // out of reach.
    let ring = [
        p(0, 0),
        p(30, 0),
        p(30, 300),
        p(-70, 300),
        p(-70, 200),
        p(0, 200),
    ];
    let open = Lot::new(&ring, vec![p(0, 0), p(30, 0)], &streets, None);
    for depth in [60, 90] {
        let share = open.footprint(depth).and_then(|hall| reached(&open, &hall));
        assert!(share.is_none_or(|share| share > 85), "{depth}: {share:?}");
    }
}

#[test]
fn a_piece_has_room_for_a_building_if_its_lot_does() {
    let streets = round(&[(-900, -30), (1200, -30), (1200, 1200), (-900, 1200)], 60);
    // Twelve lots back on to the ground, which is deep enough only past them.
    let corners = (1..=12).map(|k| p(30 + 40 * k, 200));
    let front = [p(0, 0), p(30, 0), p(30, 200)];
    let rear = [
        p(1000, 200),
        p(1000, 300),
        p(450, 300),
        p(450, 225),
        p(0, 225),
    ];
    let ground: Vec<Point> = front.into_iter().chain(corners).chain(rear).collect();
    let partition = Partition::of(&ground, std::slice::from_ref(&ground), &streets).unwrap();
    assert!(partition.lots()[0].footprint(60).is_some());
    assert_eq!(partition.worth(0), (true, true));
}

#[test]
fn a_narrow_lot_that_widens_to_the_back_is_not_a_passage() {
    let streets = round(&[(-900, -30), (900, -30), (900, 1200), (-900, 1200)], 60);
    let lot = |ring: &[Point]| Lot::new(ring, vec![p(0, 0), p(32, 0)], &streets, None);
    for (west, east) in [(0, 132), (-60, 92), (-100, 32), (-150, 182)] {
        let lot = lot(&[p(0, 0), p(32, 0), p(east, 300), p(west, 300)]);
        assert!(!lot.has_passage() && lot.footprint(90).is_some(), "{west}");
    }
    // One side has a jog of 1 m.
    let lot = lot(&[
        p(0, 0),
        p(32, 0),
        p(32, 100),
        p(42, 100),
        p(42, 300),
        p(0, 300),
    ]);
    assert!(!lot.has_passage() && lot.footprint(90).is_some());
}

/// How far `p` is from the edge of `ring`, in decimetres, rounded down. It is `None` for a point that is
/// not on the land of `ring`.
fn inside(p: Point, ring: &[Point]) -> Option<u64> {
    let away = edges_of(ring).map(|(a, b)| squared_distance_to_segment(p, a, b).distance_floor());
    let is_on = locate(p, ring) != Location::Outside;
    away.min().filter(|_| is_on)
}

#[test]
fn a_point_on_a_lot_is_a_metre_inside_it_and_clear_of_its_building() {
    let streets = round(&[(-300, -30), (500, -30), (500, 600), (-300, 600)], 60);
    let lot = |ring: &[Point]| Lot::new(ring, vec![ring[0], ring[1]], &streets, Some(0));
    let deep = lot(&[p(0, 0), p(80, 0), p(80, 200), p(0, 200)]);
    for (along, back, at) in [
        (45, 160, p(45, 160)),
        // It is moved in from the rear, whether it is on the lot or not, and from the sides.
        (45, 195, p(45, 189)),
        (45, 500, p(45, 189)),
        (78, 100, p(70, 100)),
        (500, 100, p(70, 100)),
    ] {
        assert_eq!(deep.point(along, back, &[]), Some(at), "{along}, {back}");
    }
    // A lot too narrow for that has it in the middle.
    let narrow = lot(&[p(0, 0), p(16, 0), p(16, 200), p(0, 200)]);
    assert_eq!(narrow.point(2, 100, &[]), Some(p(8, 100)));
    // At the sharp end of a block, the nearest place on the lot is on its edge.
    let sharp = lot(&[p(0, 0), p(80, 0), p(0, 60)]);
    let at = sharp.point(45, 160, &[]).unwrap();
    assert!(inside(at, &sharp.ring) >= Some(10), "{at:?}");
    // The yard behind the house is only a metre deep.
    let shallow = lot(&[p(0, 0), p(80, 0), p(80, 130), p(0, 130)]);
    let house = vec![p(0, 0), p(80, 0), p(80, 120), p(0, 120)];
    let at = shallow.point(45, 160, &[house]);
    assert_eq!(at, Some(p(45, 120)));
    // With no yard, it is in the house and not on the edge of the lot.
    let at = shallow
        .point(45, 160, std::slice::from_ref(&shallow.ring))
        .unwrap();
    assert_eq!(inside(at, &shallow.ring), Some(10));
    // The yard is further back than the point, or beside the house where the lot is wider than its
    // front.
    let house = [p(0, 0), p(80, 0), p(80, 120), p(0, 120)];
    assert_eq!(deep.point(2, 100, &[house.to_vec()]), Some(p(10, 120)));
    let ring = [
        p(0, 0),
        p(40, 0),
        p(40, 100),
        p(120, 100),
        p(120, 200),
        p(0, 200),
    ];
    let house = [p(0, 0), p(40, 0), p(40, 200), p(0, 200)];
    let at = lot(&ring).point(20, 195, &[house.to_vec()]);
    assert_eq!(at, Some(p(40, 189)));
}

#[test]
fn a_point_that_is_moved_is_clear_of_every_building_on_the_lot() {
    let streets = round(&[(-300, -30), (500, -30), (500, 600), (-300, 600)], 60);
    let ring = [p(0, 0), p(80, 0), p(80, 200), p(0, 200)];
    let lot = Lot::new(&ring, vec![ring[0], ring[1]], &streets, Some(0));
    let house = vec![p(0, 0), p(80, 0), p(80, 120), p(0, 120)];
    let cottage = vec![p(20, 150), p(80, 150), p(80, 200), p(20, 200)];
    let at = |buildings: &[Vec<Point>]| lot.point(45, 195, buildings);
    assert_eq!(at(std::slice::from_ref(&house)), Some(p(45, 189)));
    assert_eq!(at(&[house.clone(), cottage.clone()]), Some(p(19, 189)));
    assert_eq!(at(&[cottage, house]), Some(p(19, 189)));
}

#[test]
fn a_building_stands_on_the_part_of_its_lot_that_it_is_given() {
    let streets = round(&[(-300, -30), (500, -30), (500, 600), (-300, 600)], 60);
    // The sides lean, by one across for ten back.
    let ring = [p(0, 0), p(80, 0), p(100, 200), p(20, 200)];
    let lot = Lot::new(&ring, vec![ring[0], ring[1]], &streets, Some(0));
    let whole = lot.footprint_at((0, None), 0, Some(90));
    assert_eq!(whole, lot.footprint(90));
    // It shares the wall at the end of the front with a neighbour, and the other is square to the
    // front.
    let house = lot.footprint_at((15, None), 0, Some(90)).unwrap();
    assert_eq!(house, [p(15, 0), p(80, 0), p(89, 90), p(15, 90)]);
    let cottage = lot.footprint_at((20, Some(50)), 120, Some(60)).unwrap();
    assert_eq!(cottage, [p(20, 120), p(70, 120), p(70, 180), p(20, 180)]);
    // It is made shallower to fit, and there is nothing where there is no room for the least building.
    let shallow = lot.footprint_at((20, Some(50)), 130, Some(120)).unwrap();
    assert_eq!(shallow, [p(20, 130), p(70, 130), p(70, 190), p(20, 190)]);
    for (along, back) in [((20, Some(50)), 180), ((60, Some(20)), 0), ((80, None), 0)] {
        assert_eq!(lot.footprint_at(along, back, Some(60)), None);
    }
    assert_eq!(lot.corner(30, 40), Some(p(30, 40)));
    assert_eq!((lot.corner(5, 100), lot.corner(81, 0)), (None, None));
}

#[test]
fn a_corner_of_a_footprint_that_is_rounded_off_a_slanted_front_is_on_the_lot() {
    let streets = round(&[(-300, -300), (700, -300), (700, 700), (-300, 700)], 60);
    for (x, y) in [(100, 37), (90, -41), (71, 70), (13, 99)] {
        let ring = [p(0, 0), p(x, y), p(x - 2 * y, y + 2 * x), p(-2 * y, 2 * x)];
        let lot = Lot::new(&ring, vec![ring[0], ring[1]], &streets, Some(0));
        for along in 0..=lot.width() {
            let corner = lot.corner(along, 0).unwrap();
            assert_ne!(locate(corner, &ring), Location::Outside);
            let front = [(ring[0], ring[1])].into_iter();
            assert!(is_near(corner, front, 3), "{along}: {corner:?}");
        }
        // Rounding its corners does not make the least building too narrow.
        for along in 5..=60 {
            let least = lot.footprint_at((along, Some(30)), 0, Some(60));
            assert!(least.is_some(), "({x}, {y}), {along}");
            assert_eq!(lot.footprint_at((along, Some(28)), 0, Some(60)), None);
        }
    }
    // One that is off the lot by more than rounding is still off it.
    let ring = [p(0, 0), p(80, 0), p(100, 200), p(20, 200)];
    let lot = Lot::new(&ring, vec![ring[0], ring[1]], &streets, Some(0));
    assert_eq!((lot.corner(4, 60), lot.corner(30, 203)), (None, None));
}

#[test]
fn buildings_on_open_ground_are_as_wide_as_they_are_given_and_leave_it_open_together() {
    let streets = round(&[(-300, -30), (500, -30), (500, 600), (-300, 600)], 60);
    // Behind the passage is ground 200 dm wide and deep, measured from a line 2 dm inside it.
    let ring = [
        p(0, 0),
        p(30, 0),
        p(30, 200),
        p(200, 200),
        p(200, 400),
        p(0, 400),
    ];
    let lot = Lot::new(&ring, vec![p(0, 0), p(30, 0)], &streets, None);
    assert!(lot.has_passage());
    let rect = |(west, south), (east, north)| {
        vec![
            p(west, south),
            p(east, south),
            p(east, north),
            p(west, north),
        ]
    };
    let at_start = lot.footprint_at((0, Some(60)), 100, Some(60));
    assert_eq!(at_start, Some(rect((0, 302), (60, 362))));
    let at_end = lot.footprint_at((140, None), 0, Some(80));
    assert_eq!(at_end, Some(rect((140, 202), (200, 282))));
    let least = lot.footprint_at((0, Some(30)), 100, Some(30));
    assert_eq!(least, Some(rect((0, 302), (30, 332))));

    // Two buildings that each leave the ground behind them open, but shut it off if there is less than
    // the width of a passage between them.
    let west = rect((0, 300), (85, 340));
    for (gap, is_open) in [(30, true), (20, false)] {
        let east = rect((85 + gap, 300), (200, 340));
        assert!(lot.is_open_beside(&[&west]) && lot.is_open_beside(&[&east]));
        assert_eq!(lot.is_open_beside(&[&west, &east]), is_open, "{gap}");
    }

    // The ground behind a building that is itself behind another is shut off once, not twice, and the
    // ground under it is not shut off.
    let ring = [
        p(0, 0),
        p(30, 0),
        p(30, 200),
        p(200, 200),
        p(200, 1200),
        p(0, 1200),
    ];
    let long = Lot::new(&ring, vec![p(0, 0), p(30, 0)], &streets, None);
    let near = rect((0, 1080), (200, 1110));
    let far = rect((0, 1145), (200, 1175));
    assert!(long.is_open_beside(&[&near, &far]) && long.is_open_beside(&[&far, &near]));
    assert!(long.is_open_beside(&[&rect((0, 1050), (200, 1080)), &far]));
    assert!(!long.is_open_beside(&[&rect((0, 1030), (200, 1060)), &far]));

    // A yard with buildings all round it is theirs, in whatever order they are given, but not one that is
    // open on the side away from the front.
    for back in [0, 40] {
        let barns = [
            rect((0, 900 - back), (200, 930 - back)),
            rect((170, 930 - back), (200, 1170 - back)),
            rect((0, 1170 - back), (200, 1200 - back)),
            rect((0, 930 - back), (30, 1170 - back)),
        ];
        for first in 0..4 {
            let mut around: Vec<&[Point]> = (0..4).map(|n| &barns[(first + n) % 4][..]).collect();
            assert!(long.is_open_beside(&around), "{back}, {first}");
            around.reverse();
            assert!(long.is_open_beside(&around), "{back}, {first}");
        }
        assert!(!long.is_open_beside(&[&barns[0], &barns[1], &barns[3]]));
    }
}

#[test]
fn a_shared_wall_in_line_with_the_passage_does_not_change_what_buildings_shut_off() {
    let streets = round(&[(-300, -30), (500, -30), (500, 600), (-300, 600)], 60);
    let east = [p(30, 220), p(130, 220), p(130, 300), p(30, 300)];
    let west = [p(-50, 220), p(30, 220), p(30, 300), p(-50, 300)];
    // The buildings reach the rear of the ground, or shut off what is behind them.
    for (rear, is_open) in [(300, true), (400, false)] {
        let ring = [
            p(0, 0),
            p(30, 0),
            p(30, 200),
            p(130, 200),
            p(130, rear),
            p(-50, rear),
            p(-50, 150),
            p(0, 150),
        ];
        let lot = Lot::new(&ring, vec![p(0, 0), p(30, 0)], &streets, None);
        assert!(lot.has_passage());
        assert_eq!(lot.is_open_beside(&[&east, &west]), is_open, "{rear}");
        assert_eq!(lot.is_open_beside(&[&west, &east]), is_open, "{rear}");
    }
}

#[test]
fn a_block_that_no_lot_fits_is_one_open_lot() {
    let ring = [p(0, 0), p(400, 0), p(400, 20), p(0, 20)];
    let streets = round(&[(-30, -30), (430, -30), (430, 50), (-30, 50)], 60);
    for mix in [&MIX[..], &[]] {
        let cut = cut(&ring, &streets, mix, &mut stream(0)).unwrap();
        assert_eq!(cut.lots.len(), 1);
        assert_eq!((&cut.lots[0].ring, cut.lots[0].kind), (&cut.ring, None));
        assert!(!cut.lots[0].frontage.is_empty());
        assert_eq!(cut.reports[0].what, What::Whole);
    }
    let turned: Vec<Point> = ring.iter().rev().copied().collect();
    let refused = cut(&turned, &streets, &MIX, &mut stream(0));
    assert_eq!(refused, Err(RingError::Clockwise));
}

#[test]
fn a_block_whose_streets_are_unknown_is_left_whole() {
    let ring = [p(0, 0), p(400, 0), p(400, 400), p(0, 400)];
    let cut = cut(&ring, &[], &MIX, &mut stream(0)).unwrap();
    assert_eq!(cut.lots.len(), 1);
    assert_eq!(cut.lots[0].footprint(90), None);
    assert_eq!(cut.lots[0].point(0, 0, &[]), None);
}

#[test]
fn a_lot_is_divided_and_joined_again() {
    let (streets, cut) = cut_round(&[(0, 0), (1500, 0), (1500, 560), (0, 560)], 60);
    let rings: Vec<Vec<Point>> = cut.lots.iter().map(|lot| lot.ring.clone()).collect();
    let mut partition = Partition::of(&cut.ring, &rings, &streets).unwrap();
    let wide = (0..rings.len())
        .max_by_key(|&n| cut.lots[n].width())
        .unwrap();
    let new = partition.divide(wide, &[]).unwrap();
    let lots = partition.lots();
    assert_eq!(lots.len(), rings.len() + 1);
    assert!(!lots[wide].frontage.is_empty() && !lots[new].frontage.is_empty());
    assert!(partition.join(wide, new));
    assert_eq!(area(&partition.lots()[wide].ring), area(&rings[wide]));
    // Lots that are not beside each other are not joined, nor is one divided that is too narrow.
    let far = (0..rings.len()).find(|&n| partition.shared(wide, n) == 0 && n != wide);
    assert!(!partition.join(wide, far.unwrap()) && !partition.join(wide, 999));
    while let Some(new) = partition.divide(wide, &[]) {
        assert!(new < 100);
    }
    assert!(partition.lots()[wide].width() < 120);
    assert_eq!(partition.divide(999, &[]), None);
}

#[test]
fn a_lot_is_not_divided_through_a_building() {
    let ring = [p(30, 30), p(330, 30), p(330, 330), p(30, 330)];
    let streets = round(&[(0, 0), (360, 0), (360, 360), (0, 360)], 60);
    let divided = |building: [Point; 4]| {
        let mut partition = Partition::whole(&ring, &streets).unwrap();
        let new = partition.divide(0, &[building.to_vec()]);
        new.map(|_| partition.lots())
    };
    let house = |from, to, top| [p(from, 30), p(to, 30), p(to, top), p(from, top)];
    assert_eq!(divided(house(30, 330, 330)), None);
    // The cut runs along the wall, which is nearer the middle than the other places clear of it.
    let building = house(30, 217, 330);
    let lots = divided(building).unwrap();
    assert_eq!(lots.len(), 2);
    let on = lots
        .iter()
        .filter(|lot| ring_contains(&lot.ring, &building));
    assert_eq!(on.count(), 1);
    assert!(lots.iter().any(|lot| lot.ring.contains(&p(217, 30))));
}

#[test]
fn lots_beside_a_street_give_way_to_other_streets_and_blocks() {
    let mut streets = round(&[(0, 0), (1500, 0), (1500, 900), (0, 900)], 60);
    streets.push(Street {
        line: vec![p(1500, 0), p(2500, 0)],
        width: 60,
    });
    let sizes = [Size {
        width: 80,
        depth: 200,
    }; 11];
    let row = beside_street(&streets, 4, Side::Left, 0, &sizes, &[]).unwrap();
    // The street that goes off to the north takes the first 30 dm.
    assert_eq!(row.plots.len(), 11);
    assert!((1530..1535).contains(&row.plots[0].ring[0].x), "{row:?}");
    let block = vec![p(2100, 30), p(2200, 30), p(2200, 300), p(2100, 300)];
    let row = beside_street(&streets, 4, Side::Left, 0, &sizes, &[block]).unwrap();
    assert_eq!(row.plots.len(), 8);
    let whole = vec![p(0, 0), p(3000, 0), p(3000, 300), p(0, 300)];
    let refused = beside_street(&streets, 4, Side::Left, 0, &sizes, &[whole]);
    assert_eq!(refused.unwrap_err().fault, Fault::NoRoom);
}

/// A random network of streets round one block or two: a ring of three to eight streets, straight or
/// curved, which can turn in and out and can be flattened to a sliver, with a street into it or
/// across it in some. Another street meets some of the straight ones part-way along, from outside the
/// ring or from inside, where it stops. The streets are up to 10 m wide. It is `None` if two of them
/// cross.
pub(super) fn random_streets(n: u64) -> Option<Vec<Street>> {
    // Sixteen directions, in order.
    const WAYS: [(i32, i32); 16] = [
        (10, 0),
        (9, 4),
        (7, 7),
        (4, 9),
        (0, 10),
        (-4, 9),
        (-7, 7),
        (-9, 4),
        (-10, 0),
        (-9, -4),
        (-7, -7),
        (-4, -9),
        (0, -10),
        (4, -9),
        (7, -7),
        (9, -4),
    ];
    let mut stream = stream(n);
    let mut below = |bound: u32| stream.below(u64::from(bound)) as i32;
    let count = 3 + below(6) as usize;
    let mut ways: Vec<usize> = Vec::new();
    while ways.len() < count {
        let way = below(16) as usize;
        if !ways.contains(&way) {
            ways.push(way);
        }
    }
    ways.sort_unstable();
    let (scale, flat) = (20 + below(130), [10, 10, 10, 4, 2, 1][below(6) as usize]);
    let corners: Vec<Point> = ways
        .iter()
        .map(|&way| {
            let reach = scale * (4 + below(7)) / 10;
            let (x, y) = WAYS[way];
            p(
                x * reach + below(21) - 10,
                y * reach * flat / 10 + below(21) - 10,
            )
        })
        .collect();
    let mut lines: Vec<Vec<Point>> = Vec::new();
    for i in 0..count {
        let ends = [corners[i], corners[(i + 1) % count]];
        let line = if below(3) == 0 {
            // It bows out or in by up to a quarter of its length.
            let (dx, dy) = (ends[1].x - ends[0].x, ends[1].y - ends[0].y);
            let bow = below(101) - 50;
            let middle = p(
                ends[0].x + dx / 2 + dy * bow / 200,
                ends[0].y + dy / 2 - dx * bow / 200,
            );
            trace(&[ends[0], middle, ends[1]], &[Step::Curved; 2])
                .ok()?
                .concat()
        } else if below(3) == 0 {
            let (dx, dy) = (ends[1].x - ends[0].x, ends[1].y - ends[0].y);
            let junction = p(ends[0].x + dx / 2, ends[0].y + dy / 2);
            // The inside is on the left.
            let out = if below(3) == 0 { -1 } else { 1 };
            let end = p(junction.x + out * dy / 4, junction.y - out * dx / 4);
            lines.push(vec![ends[0], junction]);
            lines.push(vec![junction, end]);
            vec![junction, ends[1]]
        } else {
            ends.to_vec()
        };
        lines.push(line);
    }
    let inside = p(below(21) - 10, below(21) - 10);
    match below(5) {
        // A street that stops inside.
        0 => lines.push(vec![corners[0], inside]),
        // One that goes across.
        1 => lines.push(vec![corners[0], inside, corners[count / 2]]),
        _ => {}
    }
    for line in &mut lines {
        line.dedup();
    }
    if lines.iter().any(|line| line.len() < 2) {
        return None;
    }
    let streets: Vec<Street> = lines
        .into_iter()
        .map(|line| Street {
            line,
            width: 15 + below(86) as u32,
        })
        .collect();
    let pieces: Vec<(Point, Point)> = streets
        .iter()
        .flat_map(|street| street.line.windows(2).map(|w| (w[0], w[1])))
        .collect();
    let is_plane = pieces.iter().enumerate().all(|(i, &(a, b))| {
        a != b
            && pieces[i + 1..]
                .iter()
                .all(|&(c, d)| match segment_intersection(a, b, c, d) {
                    SegmentIntersection::Disjoint => true,
                    SegmentIntersection::Touching => a == c || a == d || b == c || b == d,
                    _ => false,
                })
    });
    is_plane.then_some(streets)
}

/// The land of the blocks of some networks, in square decimetres.
#[derive(Debug, Default)]
struct Land {
    whole: i128,
    /// That of open lots other than the middles of blocks.
    left: i128,
    /// That of the middles of deep blocks.
    middle: i128,
}

/// Cuts the blocks of the first `count` random networks and validates them.
fn check_random_blocks(count: u64) {
    let (mut land, mut blocks, mut lots) = (Land::default(), 0, 0);
    let mut reports: BTreeMap<What, u32> = BTreeMap::new();
    for (n, streets) in (0..count).filter_map(|n| Some((n, random_streets(n)?))) {
        let found = enclosed(&streets);
        let mut cuts = Vec::new();
        for (b, block) in found.blocks.iter().enumerate() {
            let cut = |_: ()| {
                cut(
                    &block.ring,
                    &streets,
                    &MIX,
                    &mut stream(1000 * n + b as u64),
                )
            };
            let first = cut(()).unwrap();
            assert_eq!(Ok(&first), cut(()).as_ref(), "{n}");
            for report in &first.reports {
                *reports.entry(report.what).or_default() += 1;
            }
            land.whole += area(&first.ring);
            let unreached = first.lots.iter().filter(|lot| lot.frontage.is_empty());
            assert_eq!(unreached.count(), 0, "{n}: ground that is on no street");
            for lot in &first.lots {
                let has_room = lot.footprint(60).is_some();
                assert!(lot.kind.is_none() || has_room, "{n}: {lot:?}");
                // A hall in the middle leaves the way to the rest of the ground open.
                let hall = lot.footprint(90).filter(|_| lot.has_passage());
                let share = hall.and_then(|hall| reached(lot, &hall));
                let is_open = share.is_none_or(|share| share > 85);
                assert!(is_open, "{n}: the passage of {lot:?} is shut");
                // A well in the yard is at least a metre inside.
                let well = lot.point(45, 160, &[]).and_then(|at| inside(at, &lot.ring));
                assert!(lot.kind.is_none() || well >= Some(10), "{n}: {lot:?}");
                lots += usize::from(lot.kind.is_some());
                if lot.kind.is_none() {
                    let is_middle = lot.width() <= 36 && area(&lot.ring) >= 10_000;
                    let of = if is_middle {
                        &mut land.middle
                    } else {
                        &mut land.left
                    };
                    *of += area(&lot.ring);
                }
            }
            // Along a street, there are houses or a report of why not.
            for (a, b) in edges_of(&first.ring) {
                if squared_distance(a, b) < 60 * 60 {
                    continue;
                }
                let middle = p(a.x + (b.x - a.x) / 2, a.y + (b.y - a.y) / 2);
                let is_beside = streets.iter().any(|street| {
                    let reach = street.width.div_ceil(2) + 9;
                    is_near(middle, street.line.windows(2).map(|w| (w[0], w[1])), reach)
                });
                // A passage is 3 m wide.
                let is_built = first
                    .lots
                    .iter()
                    .any(|lot| lot.kind.is_some() && is_near(middle, edges_of(&lot.ring), 40));
                assert!(
                    !is_beside || is_built || !first.reports.is_empty(),
                    "{n}: nothing at {middle:?}"
                );
            }
            blocks += 1;
            let houses = houses(&first.lots);
            cuts.push((first.ring, first.lots, houses));
        }
        let found = findings(&streets, &cuts);
        assert!(found.is_empty(), "{n}: {found:#?}");
    }
    let summary = format!("{blocks} blocks, {lots} lots, {land:?}, {reports:?}");
    println!("{summary}");
    assert!(blocks as u64 >= count / 2, "{summary}");
    assert!(100 * land.left <= 5 * land.whole, "{summary}");
}

#[test]
fn random_blocks_are_cut_into_lots_that_validate() {
    check_random_blocks(40);
}

#[test]
#[ignore = "five thousand networks, for the nightly run"]
fn many_random_blocks_are_cut_into_lots_that_validate() {
    check_random_blocks(5000);
}

/// A block's lots, divided and joined at random by twelve tries, with the number of each that was done.
/// The buildings `houses` stay on their lots, a lot that is divided or joined has room for a building,
/// and every lot stays on a street.
fn changed(
    (ring, lots): (Vec<Point>, Vec<Lot>),
    streets: &[Street],
    houses: &[Vec<Point>],
    draws: &mut Stream,
) -> (Vec<Point>, Vec<Lot>, [u64; 2]) {
    let mut done = [0; 2];
    // The lots are read back from their rings, as from a document.
    let rings: Vec<Vec<Point>> = lots.iter().map(|lot| lot.ring.clone()).collect();
    let mut partition = Partition::of(&ring, &rings, streets).unwrap();
    let on_street = |lots: &[Lot]| lots.iter().filter(|lot| !lot.frontage.is_empty()).count();
    let has_room = |lot: &Lot| lot.footprint(60).is_some();
    let mut before = partition.lots();
    for _ in 0..12 {
        let count = before.len() as u64;
        let (a, b) = (draws.below(count) as usize, draws.below(count) as usize);
        if draws.below(2) == 0 {
            if let Some(new) = partition.divide(a, houses) {
                done[0] += 1;
                let lots = partition.lots();
                assert_eq!(on_street(&lots), on_street(&before) + 1);
                assert!(has_room(&lots[a]) && has_room(&lots[new]), "{:?}", lots[a]);
            }
        } else if partition.join(a, b) {
            done[1] += 1;
            let lots = partition.lots();
            assert!(on_street(&lots) + 1 >= on_street(&before));
            let had_room = has_room(&before[a]) || has_room(&before[b]);
            let whole = &lots[if b < a { a - 1 } else { a }];
            assert!(has_room(whole) || !had_room, "{whole:?}");
        }
        before = partition.lots();
        for (n, lot) in before.iter().enumerate() {
            assert_eq!(partition.worth(n), (true, has_room(lot)), "{lot:?}");
        }
    }
    let lots = partition.lots();
    assert_eq!(on_street(&lots), lots.len(), "a lot is on no street");
    (partition.ring(), lots, done)
}

/// Divides and joins lots of the blocks of the first `count` random networks at random, and validates
/// them.
fn check_changes(count: u64) {
    let (mut divided, mut joined) = (0, 0);
    for (n, streets) in (0..count).filter_map(|n| Some((n, random_streets(n)?))) {
        let mut draws = stream(n);
        for block in &enclosed(&streets).blocks {
            let cut = cut(&block.ring, &streets, &MIX, &mut draws).unwrap();
            let (mut ring, mut lots) = (cut.ring, cut.lots);
            // A third of the lots are vacant.
            let mut houses = houses(&lots);
            houses.retain(|_| draws.below(3) != 0);
            for _ in 0..3 {
                let done;
                (ring, lots, done) = changed((ring, lots), &streets, &houses, &mut draws);
                divided += done[0];
                joined += done[1];
                let found = findings(&streets, &[(ring.clone(), lots.clone(), houses.clone())]);
                assert!(found.is_empty(), "{n}: {found:#?}");
            }
        }
    }
    assert!(
        divided >= count / 2 && joined >= count / 2,
        "{divided}, {joined}"
    );
}

#[test]
fn blocks_back_to_back_with_no_street_between_do_not_overlap() {
    let streets = [
        Street {
            line: vec![p(-1997, -307), p(1997, 307)],
            width: 60,
        },
        Street {
            line: vec![p(-1997, 593), p(1997, 1207)],
            width: 60,
        },
        Street {
            line: vec![p(-1997, -307), p(-1997, 593)],
            width: 60,
        },
    ];
    let south = [p(0, 31), p(1997, 338), p(1997, 757), p(0, 450)];
    let north = [p(0, 450), p(1997, 757), p(1997, 1176), p(0, 869)];
    for n in 0..8 {
        let mut draws = stream(n);
        let blocks = [&south, &north].map(|ring| {
            let cut = cut(ring, &streets, &MIX, &mut draws).unwrap();
            let houses = houses(&cut.lots);
            let (ring, lots, _) = changed((cut.ring, cut.lots), &streets, &houses, &mut draws);
            (ring, lots, houses)
        });
        // Lots joined along so long a block can have a house far from their entrance.
        let mut found = findings(&streets, &blocks);
        found.retain(|finding| finding.code != "entrance-far-from-structure");
        assert!(found.is_empty(), "{n}: {found:#?}");
    }
}

#[test]
fn lots_divided_and_joined_at_random_validate() {
    check_changes(6);
}

#[test]
#[ignore = "a thousand networks, for the nightly run"]
fn lots_of_many_blocks_divided_and_joined_at_random_validate() {
    check_changes(1000);
}

/// Lots `width` wide and as deep as their rows, `count` of them.
fn wanted(count: usize, width: u32) -> Vec<Wanted<'static>> {
    let lot = Wanted {
        width,
        ..Wanted::default()
    };
    vec![lot; count]
}

/// Asserts that `cut` has each of the lots `wanted` once, about as wide as it is described and at its
/// place.
fn assert_listed(cut: &Cut, wanted: &[Wanted<'_>]) {
    let mut found: Vec<usize> = cut.lots.iter().filter_map(|lot| lot.kind).collect();
    found.sort_unstable();
    assert_eq!(found, (0..wanted.len()).collect::<Vec<_>>());
    for lot in &cut.lots {
        let Some(wanted) = lot.kind.map(|n| wanted[n]) else {
            continue;
        };
        let width = lot.width();
        let is_as_wide = 5 * width >= 4 * wanted.width && 2 * width <= 3 * wanted.width;
        assert!(is_as_wide, "{width} for {wanted:?}");
        let is_there = |at| locate(at, &lot.ring) != Location::Outside;
        assert!(wanted.at.is_none_or(is_there), "{lot:?} for {wanted:?}");
    }
}

#[test]
fn a_block_has_every_lot_of_its_list_once() {
    let mut streets = round(&[(0, 0), (1000, 0), (1000, 600), (0, 600)], 60);
    streets[2].width = 100;
    let ring = &enclosed(&streets).blocks[0].ring;
    let mut wanted = wanted(20, 80);
    wanted[3].at = Some(p(700, 100));
    wanted[7] = Wanted {
        width: 200,
        depth: Some(120),
        at: Some(p(300, 60)),
        along: None,
    };
    let cut = cut_listed(ring, &streets, &wanted).unwrap();
    assert_listed(&cut, &wanted);
    let found = findings(
        &streets,
        &[(cut.ring.clone(), cut.lots.clone(), houses(&cut.lots))],
    );
    assert!(found.is_empty(), "{found:#?}");
    // The widest street has the first of the lots without a place, and the south the lots placed there.
    let streets_of = |n: usize| {
        let lot = cut.lots.iter().find(|lot| lot.kind == Some(n)).unwrap();
        let streets = lot.frontage.iter().map(|frontage| frontage.street);
        streets.collect::<BTreeSet<_>>()
    };
    // The first is at a corner, and so on the street to the east as well.
    let expected = [vec![1, 2], vec![2], vec![2], vec![0], vec![0], vec![0]];
    let expected = expected.map(BTreeSet::from_iter);
    assert_eq!([0, 1, 2, 3, 7, 19].map(streets_of), expected);
}

#[test]
fn a_few_lots_leave_the_rest_of_a_block_open() {
    let streets = round(&[(0, 0), (1000, 0), (1000, 900), (0, 900)], 60);
    let ring = &enclosed(&streets).blocks[0].ring;
    let mut wanted = wanted(3, 100);
    for lot in &mut wanted {
        lot.depth = Some(250);
    }
    let cut = cut_listed(ring, &streets, &wanted).unwrap();
    assert_listed(&cut, &wanted);
    let open = cut.lots.iter().filter(|lot| lot.kind.is_none());
    let open: i128 = open.map(|lot| area(&lot.ring)).sum();
    assert!(2 * open > area(ring), "{open}");
    // One lot can have the whole block.
    let whole = [Wanted {
        width: 900,
        ..Wanted::default()
    }];
    let cut = cut_listed(ring, &streets, &whole).unwrap();
    assert_eq!(cut.lots.len(), 1);
    assert_eq!(cut.lots[0].kind, Some(0));
}

#[test]
fn a_list_that_a_block_has_no_room_for_is_refused() {
    let streets = round(&[(0, 0), (1000, 0), (1000, 600), (0, 600)], 60);
    let ring = &enclosed(&streets).blocks[0].ring;
    let no_place = |wanted: &[Wanted<'_>]| match cut_listed(ring, &streets, wanted) {
        Err(ListFault::NoPlace(lots)) => lots,
        other => panic!("{other:?}"),
    };
    let many = no_place(&wanted(60, 80));
    assert!(many.contains(&59) && !many.contains(&0), "{many:?}");
    // Two lots cannot be at one place.
    let mut same = wanted(12, 80);
    same[4].at = Some(p(500, 60));
    same[5].at = same[4].at;
    let refused = no_place(&same);
    assert!(refused.contains(&4) || refused.contains(&5), "{refused:?}");
    // One cannot be off the block.
    let mut off = wanted(12, 80);
    off[2].at = Some(p(500, -500));
    assert_eq!(no_place(&off), [2]);
    let clockwise: Vec<Point> = ring.iter().rev().copied().collect();
    assert_eq!(
        cut_listed(&clockwise, &streets, &off),
        Err(ListFault::Ring(RingError::Clockwise))
    );
}

#[test]
fn lists_of_lots_fit_random_blocks() {
    let (mut fitted, mut refused) = (0, 0);
    for (n, streets) in (0..60).filter_map(|n| Some((n, random_streets(n)?))) {
        let mut cuts = Vec::new();
        for block in enclosed(&streets).blocks {
            // About as many lots as the mix gives, a few of them with depths of their own.
            let mixed = cut(&block.ring, &streets, &MIX, &mut stream(n)).unwrap();
            let kinds = mixed.lots.iter().filter(|lot| lot.kind.is_some());
            let mut wanted = wanted(3 * kinds.count() / 4, 75);
            for lot in wanted.iter_mut().step_by(3) {
                lot.depth = Some(220);
            }
            match cut_listed(&block.ring, &streets, &wanted) {
                Ok(cut) => {
                    assert_listed(&cut, &wanted);
                    fitted += 1;
                    let houses = houses(&cut.lots);
                    cuts.push((cut.ring, cut.lots, houses));
                }
                Err(ListFault::NoPlace(lots)) => {
                    assert!(!lots.is_empty());
                    refused += 1;
                }
                Err(fault) => panic!("{n}: {fault:?}"),
            }
        }
        let found = findings(&streets, &cuts);
        assert!(found.is_empty(), "{n}: {found:#?}");
    }
    println!("{fitted} fitted, {refused} refused");
    assert!(fitted > 2 * refused, "{fitted} fitted, {refused} refused");
}

/// A lot with the given width, depth and place.
fn placed(width: u32, depth: u32, at: Point) -> Wanted<'static> {
    Wanted {
        width,
        depth: Some(depth),
        at: Some(at),
        along: None,
    }
}

#[test]
fn a_row_leaves_a_gap_that_its_lots_cannot_fill() {
    let streets = round(&[(0, 0), (1000, 0), (1000, 600), (0, 600)], 60);
    let ring = &enclosed(&streets).blocks[0].ring;
    let wanted = [placed(100, 200, p(230, 60)), placed(100, 200, p(830, 60))];
    let cut = cut_listed(ring, &streets, &wanted).unwrap();
    assert_listed(&cut, &wanted);
    // The ground between them is open.
    let between = cut
        .lots
        .iter()
        .find(|lot| locate(p(530, 60), &lot.ring) != Location::Outside);
    assert_eq!(between.unwrap().kind, None);
}

#[test]
fn a_lot_has_room_for_the_passage_beside_it() {
    let streets = round(&[(0, 0), (1000, 0), (1000, 900), (0, 900)], 60);
    let ring = &enclosed(&streets).blocks[0].ring;
    let mut wanted = wanted(34, 80);
    for lot in &mut wanted {
        lot.depth = Some(200);
    }
    let cut = cut_listed(ring, &streets, &wanted).unwrap();
    assert_listed(&cut, &wanted);
    let open: Vec<&Lot> = cut.lots.iter().filter(|lot| lot.kind.is_none()).collect();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].width(), 30);
    let sides: BTreeSet<usize> = cut
        .lots
        .iter()
        .flat_map(|lot| lot.frontage.iter().map(|frontage| frontage.street))
        .collect();
    assert_eq!(sides.len(), 4);
}

#[test]
fn a_listed_row_has_its_depth_or_a_report_that_it_does_not() {
    let streets = round(&[(0, 0), (1000, 0), (1000, 460), (0, 460)], 60);
    let ring = &enclosed(&streets).blocks[0].ring;
    let cut_to = |depth: u32| {
        // The first row has nine lots, and the rest are as deep as the ground left for them.
        let mut wanted = wanted(16, 100);
        for lot in &mut wanted[..9] {
            lot.depth = Some(depth);
        }
        let cut = cut_listed(ring, &streets, &wanted).unwrap();
        assert_listed(&cut, &wanted);
        let first = cut.lots.iter().find(|lot| lot.kind == Some(1)).unwrap();
        let reports = cut.reports.iter();
        let shallower = reports.filter(|report| report.what == What::Shallower);
        (first.depth(), shallower.count())
    };
    let (depth, reports) = cut_to(250);
    assert!(depth.abs_diff(250) <= 3, "{depth}");
    assert_eq!(reports, 0);
    // The ground is 40 m deep, which leaves too little behind lots of 36 m.
    let (depth, reports) = cut_to(360);
    assert!(depth.abs_diff(200) <= 3, "{depth}");
    assert_eq!(reports, 1);
}

#[test]
fn a_placed_lot_is_on_the_stretch_of_street_nearest_to_it() {
    // The south of the block has a street at each end of it, and none in the middle.
    let ring = [p(0, 0), p(1000, 0), p(1000, 500), p(0, 500)];
    let street = |from, to| Street {
        line: vec![p(from, -30), p(to, -30)],
        width: 60,
    };
    let streets = [street(0, 400), street(600, 1000)];
    let wanted = [placed(100, 200, p(800, 40)), placed(100, 200, p(200, 40))];
    let cut = cut_listed(&ring, &streets, &wanted).unwrap();
    assert_listed(&cut, &wanted);
}

#[test]
fn a_lot_tied_to_a_street_fronts_it() {
    let mut streets = round(&[(0, 0), (1000, 0), (1000, 600), (0, 600)], 60);
    streets[0].width = 100;
    let ring = &enclosed(&streets).blocks[0].ring;
    let mut wanted = wanted(22, 80);
    for lot in &mut wanted {
        lot.depth = Some(150);
    }
    // The first of the list would be along the widest street, and the last along none of the others.
    for lot in &mut wanted[..2] {
        lot.along = Some(&[1]);
    }
    for lot in &mut wanted[18..] {
        lot.along = Some(&[0]);
    }
    let cut = cut_listed(ring, &streets, &wanted).unwrap();
    assert_listed(&cut, &wanted);
    for (n, wanted) in wanted.iter().enumerate() {
        let lot = cut.lots.iter().find(|lot| lot.kind == Some(n)).unwrap();
        let is_on = |along: &[usize]| lot.frontage.iter().any(|f| along.contains(&f.street));
        assert!(wanted.along.is_none_or(is_on), "{n}: {lot:?}");
    }
    // A street that is not beside the block has no room for a lot.
    let far = Street {
        line: vec![p(5000, 0), p(6000, 0)],
        width: 60,
    };
    let streets = [streets, vec![far]].concat();
    wanted[5].along = Some(&[4]);
    let refused = cut_listed(ring, &streets, &wanted);
    assert_eq!(refused, Err(ListFault::NoPlace(vec![5])));
}

#[test]
fn a_row_runs_the_whole_length_of_a_side_at_an_angle() {
    // The point behind a square corner can be on the edge once it is rounded.
    let streets = round(&[(0, 0), (696, 87), (622, 679), (-74, 592)], 60);
    let ring = &enclosed(&streets).blocks[0].ring;
    let mut wanted = wanted(20, 80);
    for lot in &mut wanted {
        lot.depth = Some(180);
    }
    let cut = cut_listed(ring, &streets, &wanted).unwrap();
    assert_listed(&cut, &wanted);
    let is_shorter = |report: &Report| matches!(report.what, What::Shortened | What::Shallower);
    assert!(!cut.reports.iter().any(is_shorter), "{:?}", cut.reports);
}

#[test]
fn a_lot_tied_to_one_of_the_streets_along_a_side_is_beside_that_one() {
    // The side to the south is along the first two streets, and has the first row.
    let corners = [(0, 0), (500, 0), (1000, 0), (1000, 600), (0, 600)];
    let streets = round(&corners, 60);
    let ring = &enclosed(&streets).blocks[0].ring;
    for street in [[0], [1]] {
        for first in [0, 9, 18] {
            let mut wanted = wanted(20, 80);
            for lot in &mut wanted {
                lot.depth = Some(150);
            }
            for lot in &mut wanted[first..first + 2] {
                lot.along = Some(&street);
            }
            let cut = cut_listed(ring, &streets, &wanted).unwrap();
            assert_listed(&cut, &wanted);
            let tied = cut.lots.iter().filter(|lot| {
                let place = lot.kind.filter(|place| (first..first + 2).contains(place));
                place.is_some() && lot.street(&streets) == Some(street[0])
            });
            assert_eq!(tied.count(), 2, "{street:?} {first}");
        }
    }
}

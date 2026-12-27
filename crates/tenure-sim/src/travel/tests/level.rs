//! Tests of the level distance of a segment and of its factors.

use tenure_core::height_grid::HeightGrid;
use tenure_core::layers::terrain::{Breakline, SpotHeight, Terrain};
use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::ruleset::settlements::Effect;

use super::super::level::{
    MOST_STRETCHES, Walk, level_distance, point_along, product, scaled_multiple, slope_factor,
    stretch_factor,
};
use super::*;

#[test]
fn a_stretch_takes_its_factor_from_its_slope() {
    // Over 20 m, a slope of 1% is a rise of 20 cm.
    let factor = |percent: u32| stretch_factor(20 * percent, 200);
    let listed = [0, 5, 10, 15, 20, 25, 30, 40, 50].map(factor);
    let factors = [1000, 1015, 1210, 1441, 1716, 2045, 2436, 3456, 4905];
    assert_eq!(listed, factors);
    // Two fifths of the way from 1000 to 1015.
    assert_eq!(factor(2), 1006);
    // Halfway from 1015 to 1210 is 1112.5.
    assert_eq!(stretch_factor(150, 200), 1113);
    // Halfway from 2436 to 3456.
    assert_eq!(factor(35), 2946);
    assert_eq!(factor(51), 4905);
    assert_eq!(factor(400), 4905);
    // Two nodes at one point have no slope.
    assert_eq!(stretch_factor(0, 0), 1000);
}

/// Ground that rises 10% eastward from the west edge to a ridge at 40 m, and falls 10% from there.
fn ridge() -> HeightGrid {
    let spot = |x, y, height| SpotHeight {
        at: Point::new(x, y),
        height,
    };
    let terrain = Terrain {
        terraces: Vec::new(),
        spot_heights: vec![
            spot(0, 0, 0),
            spot(0, 400, 0),
            spot(1000, 0, -200),
            spot(1000, 400, -200),
        ],
        breaklines: vec![Breakline {
            vertices: vec![(Point::new(400, 0), 400), (Point::new(400, 400), 400)],
        }],
    };
    let plane = Rect::new(Point::new(0, 0), Point::new(1000, 400));
    HeightGrid::bake(plane, &terrain).unwrap()
}

#[test]
fn a_segments_slope_is_the_average_of_its_stretches() {
    let ground = ridge();
    let line = |to: i32| [Point::new(0, 200), Point::new(to, 200)];
    // The heights are those of the middles of the cells: 20, 220 and 380 at 0, 20 and 40 m. The
    // slopes are 10% and 8%, whose factors are 1210 and 1132.
    assert_eq!(slope_factor(&line(400), 400, &ground, false), 1171);
    // Then 180 and -20 at 60 and 80 m, for two slopes of 10%. The average is 1190.5.
    assert_eq!(slope_factor(&line(800), 800, &ground, false), 1191);
    // A bridge from end to end falls 40 cm in 80 m, which is a tenth of the way to 1015.
    assert_eq!(slope_factor(&line(800), 800, &ground, true), 1002);
    // A segment shorter than 30 m is one stretch.
    assert_eq!(slope_factor(&line(80), 80, &ground, false), 1210);
    assert_eq!(slope_factor(&line(0), 0, &ground, false), 1000);
    // A point on the east edge of the plane takes the last cell, at 980, whose height is -180.
    let edge = [Point::new(800, 200), Point::new(1000, 200)];
    assert_eq!(
        slope_factor(&edge, 200, &ground, false),
        stretch_factor(160, 200)
    );
}

#[test]
fn a_very_long_segment_has_no_more_stretches_than_the_most() {
    let ground = ridge();
    // From the foot of the slope to the ridge and back, again and again: 2 stretches a piece.
    let zigzag = |pieces: u32| {
        let ends = [Point::new(0, 200), Point::new(400, 200)];
        let line: Vec<Point> = ends.into_iter().cycle().take(pieces as usize + 1).collect();
        slope_factor(&line, u64::from(pieces) * 400, &ground, false)
    };
    let pieces = u32::try_from(MOST_STRETCHES / 2).unwrap();
    assert_eq!(zigzag(pieces), zigzag(1));
    // With four times the length, each stretch goes there and back, and so has no rise.
    assert_eq!(zigzag(4 * pieces), 1000);
}

#[test]
fn a_walk_finds_the_same_points_as_separate_searches() {
    let line = [(0, 0), (0, 0), (30, 40), (30, 40), (31, 40), (0, 40)];
    let line = line.map(|(x, y)| Point::new(x, y));
    let mut walk = Walk::new(&line);
    for offset in 0..=100 {
        assert_eq!(walk.point_at(offset), point_along(&line, offset));
        assert_eq!(walk.point_at(offset), point_along(&line, offset));
    }
}

#[test]
fn a_point_along_a_line_is_found_piece_by_piece() {
    let line = [(0, 0), (100, 0), (100, 0), (100, 50)].map(|(x, y)| Point::new(x, y));
    let at = |offset| {
        let p = point_along(&line, offset);
        (p.x, p.y)
    };
    assert_eq!([at(0), at(99), at(100)], [(0, 0), (99, 0), (100, 0)]);
    assert_eq!(
        [at(101), at(150), at(200)],
        [(100, 1), (100, 50), (100, 50)]
    );
    // A piece from the origin to (-3, 4) measures 5: two of those are -1.2 and 1.6.
    let back = [Point::new(0, 0), Point::new(-3, 4)];
    assert_eq!(point_along(&back, 2), Point::new(-1, 2));
}

#[test]
fn the_factors_are_multiplied_and_rounded_once() {
    let state = SegmentState {
        works: 800,
        band: Band::Busy,
        ..OPEN
    };
    // 1000 × 1.210 × 0.800 × 1.115 is 1079.32.
    assert_eq!(level_distance(1000, 1210, state), 1079);
    assert_eq!(level_distance(1000, 1000, OPEN), 1000);
    // Half a decimetre is rounded up, and a segment is never shorter than one.
    let half = SegmentState { works: 500, ..OPEN };
    assert_eq!(level_distance(5, 1000, half), 3);
    assert_eq!(level_distance(0, 1000, OPEN), 1);
    let worst = SegmentState {
        works: 1_000_000,
        band: Band::Full,
        ..OPEN
    };
    assert_eq!(level_distance(1_000_000, 4905, worst), u32::MAX);
    let factors = [Band::Free, Band::Busy, Band::Crowded, Band::Full].map(Band::factor);
    assert_eq!(factors, [1000, 1115, 1347, 1914]);
}

#[test]
fn a_works_multiple_moves_toward_1000_as_it_wears() {
    let paving = |condition| scaled_multiple(800, condition, 500, 100);
    assert_eq!([paving(1000), paving(500)], [800, 800]);
    assert_eq!([paving(300), paving(101)], [900, 1000]);
    // A quarter of the way from 1000 to 1002 and to 998 is half a thousandth, rounded up.
    assert_eq!(scaled_multiple(1002, 200, 500, 100), 1001);
    assert_eq!(scaled_multiple(998, 200, 500, 100), 1000);

    assert_eq!(product(900, 900), 810);
    assert_eq!(product(1500, 1), 2);
    assert_eq!(product(1, 1), 1);
    assert_eq!(product(1_000_000, 1_000_000), 1_000_000);
}

#[test]
fn the_works_on_a_segment_decide_who_can_use_it() {
    let ruleset = ruleset();
    let state = |kind: &str, works: &[(&str, u32)], in_season: bool| {
        let works: Vec<(Id, u32)> = works.iter().map(|&(kind, c)| (id(kind), c)).collect();
        let works: Vec<Work<'_>> = works
            .iter()
            .map(|&(ref kind, condition)| Work { kind, condition })
            .collect();
        let season = |_: &Id| in_season;
        SegmentState::new(&ruleset.mechanisms, &id(kind), &works, Band::Free, season)
    };
    assert_eq!(state("road", &[], false), OPEN);
    // The ox cart, which has capital, can't use a footpath.
    let footpath = SegmentState {
        leg: 1,
        carts: false,
        ..OPEN
    };
    assert_eq!(state("footpath", &[], false), footpath);
    // Paving is quicker until it has failed, and is no quicker then.
    let paved = SegmentState { works: 800, ..OPEN };
    assert_eq!(state("road", &[("paving", 1000)], true), paved);
    assert_eq!(state("road", &[("paving", 100)], true), OPEN);
    // A bridge makes a river a road until it fails, and then nobody can cross.
    let bridge = SegmentState {
        carried: true,
        ..OPEN
    };
    assert_eq!(state("river", &[("bridge", 251)], true), bridge);
    let fallen = state("river", &[("bridge", 250)], true);
    assert_eq!((fallen.way, fallen.carried), (Way::Closed, true));
    assert_eq!(
        state("road", &[("bridge", 0), ("paving", 1000)], true).way,
        Way::Closed
    );
    // A canal has a season, and a river has none.
    assert_eq!(state("river", &[], false).way, Way::Water);
    assert_eq!(state("canal", &[], true).way, Way::Water);
    assert_eq!(state("canal", &[], false).way, Way::Closed);
    // A bridge over a canal is a road, which is open whatever the canal's season.
    assert_eq!(state("canal", &[("bridge", 1000)], false), bridge);
}

#[test]
#[should_panic(expected = "there is no kind of leg `stairs`")]
fn a_kind_of_segment_that_the_ruleset_does_not_declare_is_refused() {
    let ruleset = ruleset();
    let _ = SegmentState::new(&ruleset.mechanisms, &id("stairs"), &[], Band::Free, |_| {
        true
    });
}

#[test]
fn the_order_in_which_works_are_given_does_not_matter() {
    let mut ruleset = ruleset();
    let declared = &mut ruleset.mechanisms.settlements.works;
    let work = |name: &str, leg_kind: Option<&str>, time: u32| {
        let mut work = declared.get("paving").unwrap().clone();
        work.id = id(name);
        work.effects = vec![Effect::Route {
            leg_kind: leg_kind.map(id),
            capacity: None,
            time: Some(time.into()),
            closes: false,
        }];
        work
    };
    let kinds = vec![
        work("a", Some("river"), 1500),
        work("b", None, 1),
        work("c", Some("road"), 700),
    ];
    *declared = Declarations::new(kinds).unwrap();

    let names = ["a", "b", "c"].map(id);
    let mut works = names.each_ref().map(|kind| Work {
        kind,
        condition: 1000,
    });
    let state = |works: &[Work<'_>]| {
        SegmentState::new(&ruleset.mechanisms, &id("road"), works, Band::Free, |_| {
            true
        })
    };
    // By `a` and `b` 1.5 is rounded to 2, and then with `c` 1.4 to 1. The other way round, 0.7 would
    // be rounded to 1, and 1.5 to 2.
    let expected = SegmentState {
        way: Way::Water,
        leg: 2,
        carts: false,
        works: 1,
        ..OPEN
    };
    assert_eq!(state(&works), expected);
    works.reverse();
    assert_eq!(state(&works), expected);
}

//! Tests of directions on the plane.

use super::super::compass::Direction;
use super::*;

fn direction(x: i32, y: i32) -> Direction {
    Direction::new(Point::new(100, 100), Point::new(100 + x, 100 + y))
}

#[test]
fn a_direction_is_nearest_to_one_of_sixteen_points() {
    let nearest = |x, y| direction(x, y).nearest();
    let axes = [nearest(9, 0), nearest(0, 9), nearest(-9, 0), nearest(0, -9)];
    assert_eq!(axes, [0, 4, 8, 12]);
    let diagonals = [
        nearest(9, 9),
        nearest(-9, 9),
        nearest(-9, -9),
        nearest(9, -9),
    ];
    assert_eq!(diagonals, [2, 6, 10, 14]);
    // The points between them are at a slope of 0.414 from an axis.
    let first = [
        nearest(99, 41),
        nearest(41, 99),
        nearest(-41, 99),
        nearest(-99, 41),
    ];
    assert_eq!(first, [1, 3, 5, 7]);
    let second = [
        nearest(-99, -41),
        nearest(-41, -99),
        nearest(41, -99),
        nearest(99, -41),
    ];
    assert_eq!(second, [9, 11, 13, 15]);
    // Halfway from an axis to the next point is a slope of 0.2071, and from there to the diagonal,
    // of 0.7071.
    assert_eq!([nearest(10_000, 2071), nearest(10_000, 2072)], [0, 1]);
    assert_eq!([nearest(10_000, 7071), nearest(10_000, 7072)], [1, 2]);
    assert_eq!(nearest(0, 0), 0);
}

#[test]
fn a_direction_lies_in_proportion_between_two_points() {
    let north = direction(-1000, 5000);
    // A slope of 0.2 from north, toward the west, of the 0.414214 to the next point.
    assert_eq!(north.points, [4, 5]);
    assert_eq!((north.part, north.whole), (1_000_000_000, 2_071_070_000));
    let east = direction(5000, -3500);
    // A slope of 0.7 from east, toward the south, less 0.414214, of the 0.585786 to the diagonal.
    assert_eq!(east.points, [15, 14]);
    assert_eq!((east.part, east.whole), (1_428_930_000, 2_928_930_000));
}

#[test]
fn a_direction_and_its_opposite_lie_on_the_same_lines() {
    for x in -12..=12 {
        for y in -12..=12 {
            let (there, back) = (direction(x, y), direction(-x, -y));
            assert_eq!(there.lines(), back.lines());
            assert_eq!((there.part, there.whole), (back.part, back.whole));
            let half = if (x, y) == (0, 0) { 0 } else { 8 };
            assert_eq!(back.nearest(), (there.nearest() + half) % 16);
        }
    }
}

#[test]
fn a_value_is_blended_from_those_of_the_two_points() {
    // A fifth of the way from the first point to the second.
    let direction = Direction {
        points: [0, 1],
        part: 1,
        whole: 5,
    };
    assert_eq!(direction.blend([100, 200]), 120);
    assert_eq!(direction.blend([-100, 100]), -60);
    // 0.4 and 0.6, and then -0.4 and -0.6.
    assert_eq!([direction.blend([0, 2]), direction.blend([0, 3])], [0, 1]);
    assert_eq!(
        [direction.blend([0, -2]), direction.blend([0, -3])],
        [0, -1]
    );
}

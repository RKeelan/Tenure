//! The level distance of a street segment: its length multiplied by factors for its slope, the
//! works on it and how crowded it is.

use tenure_core::document::Id;
use tenure_core::geom::Point;
use tenure_core::height_grid::{CELL_SIZE, HeightGrid};
use tenure_core::query::piece_length;
use tenure_core::ruleset::mechanisms::Mechanisms;
use tenure_core::ruleset::settlements::Effect;

/// The factor that changes nothing.
pub(super) const WHOLE: u32 = 1000;

/// The factor for slope at slopes in thousandths, from Tobler's hiking function: the time up and
/// the time down, averaged, over the time on the level.
const SLOPE_FACTORS: [(u32, u32); 9] = [
    (0, 1000),
    (50, 1015),
    (100, 1210),
    (150, 1441),
    (200, 1716),
    (250, 2045),
    (300, 2436),
    (400, 3456),
    (500, 4905),
];

/// The length that the stretches of a segment are near.
const STRETCH: u64 = 200;

/// The most stretches of a segment, which bounds the time that its slope takes. Only a segment of
/// over 200 km has longer stretches for it.
pub(super) const MOST_STRETCHES: u128 = 10_000;

/// The greatest factor for works, which is also the greatest that a ruleset gives a work.
const MOST_WORKS: u64 = 1_000_000;

/// How crowded a segment is, by the walkers a minute that pass along each metre of its width in the
/// busiest hour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Band {
    /// Up to 45, where walking hardly slows.
    #[default]
    Free,
    /// Over 45 and up to 60.
    Busy,
    /// Over 60 and up to 73.5.
    Crowded,
    /// Over 73.5, which is more than a street can pass.
    Full,
}

impl Band {
    /// The factor for crowding, in thousandths, from Weidmann's curve of speed against density.
    #[must_use]
    pub const fn factor(self) -> u32 {
        match self {
            Self::Free => WHOLE,
            Self::Busy => 1115,
            Self::Crowded => 1347,
            Self::Full => 1914,
        }
    }
}

/// A finished work on a segment.
#[derive(Clone, Copy, Debug)]
pub struct Work<'a> {
    /// Its kind of work, as the ruleset declares it.
    pub kind: &'a Id,
    /// Its condition, in thousandths.
    pub condition: u32,
}

/// Who can use a segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Nobody: it isn't built, is out of season or has fallen.
    Closed,
    /// Whoever goes by land.
    Land,
    /// Boats.
    Water,
}

/// What travel along a segment depends on, besides the shape of the segment and of the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentState {
    /// Who can use it.
    pub way: Way,
    /// The position of its kind of leg among those that the ruleset declares, which its works may
    /// change.
    pub leg: u16,
    /// Whether, on land, every mode of carriage that has capital and goes by land can use it.
    pub carts: bool,
    /// The factor for the works on it, in thousandths, from 1 to 1,000,000.
    pub works: u32,
    /// Whether a work such as a bridge carries it, so that the ground between its ends does not
    /// matter.
    pub carried: bool,
    /// How crowded it is.
    pub band: Band,
}

impl SegmentState {
    /// The state of a finished segment of the kind `kind` with `works` on it, given whether it is
    /// now in the season named by a mark of the calendar.
    ///
    /// The works are taken in the order of their kinds, whatever the order of `works`. If several that
    /// have not failed say what kind the segment is, the first of them decides.
    ///
    /// # Panics
    ///
    /// If the ruleset does not declare the segment's kind or that of a work, which validating the
    /// city against the ruleset reports.
    pub fn new(
        mechanisms: &Mechanisms,
        kind: &Id,
        works: &[Work<'_>],
        band: Band,
        in_season: impl Fn(&Id) -> bool,
    ) -> Self {
        let mut works = works.to_vec();
        works.sort_unstable_by_key(|work| work.kind);
        let mut made = None;
        let mut factor = WHOLE;
        let mut carried = false;
        let mut fallen = false;
        for work in works {
            let declared = mechanisms.settlements.works.get(work.kind.as_str());
            let declared =
                declared.unwrap_or_else(|| panic!("the ruleset declares no work `{}`", work.kind));
            let levels = &declared.condition;
            let (scaled, failed) = (levels.scaled.get(), levels.failed.get());
            for effect in &declared.effects {
                let Effect::Route {
                    leg_kind,
                    time,
                    closes,
                    ..
                } = effect
                else {
                    continue;
                };
                carried |= closes;
                if work.condition <= failed {
                    fallen |= closes;
                    continue;
                }
                made = made.or(leg_kind.as_ref());
                if let Some(time) = time {
                    let time = scaled_multiple(time.get(), work.condition, scaled, failed);
                    factor = product(factor, time);
                }
            }
        }
        let kind = mechanisms
            .markets
            .leg_kind(made.unwrap_or(kind), "kind")
            .unwrap_or_else(|error| panic!("{}", error.message));
        let way = if fallen || kind.season.as_ref().is_some_and(|mark| !in_season(mark)) {
            Way::Closed
        } else if kind.water {
            Way::Water
        } else {
            Way::Land
        };
        let kinds = mechanisms.markets.legs.iter().flat_map(|legs| &legs.kinds);
        let leg = kinds.take_while(|other| other.id != kind.id).count();
        Self {
            way,
            leg: u16::try_from(leg).expect("a ruleset has at most 65,536 kinds of leg"),
            carts: carts_can_use(mechanisms, &kind.id),
            works: factor,
            carried,
            band,
        }
    }
}

/// Whether every mode of carriage that has capital and goes by land can use the kind of leg `kind`.
fn carts_can_use(mechanisms: &Mechanisms, kind: &Id) -> bool {
    let markets = &mechanisms.markets;
    let on_land = |leg: &Id| markets.leg_kind(leg, "legs").is_ok_and(|kind| !kind.water);
    let modes = markets.carriage.iter().flat_map(|carriage| &carriage.modes);
    modes
        .filter(|mode| !mode.capital.is_empty() && mode.legs.iter().any(on_land))
        .all(|mode| mode.legs.contains(kind))
}

/// `numerator / denominator`, rounded to the nearest whole number with halves up.
pub(super) const fn nearest(numerator: u128, denominator: u128) -> u128 {
    (2 * numerator + denominator) / (2 * denominator)
}

/// A work's multiple of travel time at a `condition` above the level of failure: whole at or above
/// the level of scaling, and moving in proportion toward 1000 below it.
pub(super) fn scaled_multiple(multiple: u32, condition: u32, scaled: u32, failed: u32) -> u32 {
    if condition >= scaled {
        return multiple;
    }
    let [multiple, condition, scaled, failed] =
        [multiple, condition, scaled, failed].map(i64::from);
    let (part, whole) = (condition - failed, scaled - failed);
    let change = (2 * (multiple - 1000) * part + whole).div_euclid(2 * whole);
    u32::try_from(1000 + change).expect("the result lies between the multiple and 1000")
}

/// The product of two factors for works.
pub(super) fn product(a: u32, b: u32) -> u32 {
    let product = (2 * u64::from(a) * u64::from(b) + 1000) / 2000;
    product.clamp(1, MOST_WORKS) as u32
}

/// The level distance of a segment of the measured length `length` and the given factors.
pub(super) fn level_distance(length: u32, slope: u32, state: SegmentState) -> u32 {
    let factors = [slope, state.works, state.band.factor()].map(u128::from);
    let product = u128::from(length) * factors[0] * factors[1] * factors[2];
    u32::try_from(nearest(product, 1_000_000_000).max(1)).unwrap_or(u32::MAX)
}

/// The factor for slope of a segment along `line`, which measures `length`: the average of those of
/// equal stretches of about 20 m, or longer if there would be more than [`MOST_STRETCHES`]. A
/// segment that a work carries is one stretch.
pub(super) fn slope_factor(
    line: &[Point],
    length: u64,
    heights: &HeightGrid,
    carried: bool,
) -> u32 {
    let count = if carried {
        1
    } else {
        nearest(length.into(), STRETCH.into()).clamp(1, MOST_STRETCHES) as u64
    };
    let mut walk = Walk::new(line);
    let mut start = (0, height_at(heights, line[0]));
    let mut sum = 0;
    for n in 1..=count {
        let offset = nearest(u128::from(n) * u128::from(length), count.into()) as u64;
        let end = (offset, height_at(heights, walk.point_at(offset)));
        sum += u128::from(stretch_factor(start.1.abs_diff(end.1), end.0 - start.0));
        start = end;
    }
    nearest(sum, count.into()) as u32
}

/// The factor for slope of a stretch that rises or falls `rise` centimetres over `length`
/// decimetres, by straight lines between those of [`SLOPE_FACTORS`].
pub(super) fn stretch_factor(rise: u32, length: u64) -> u32 {
    if length == 0 {
        return WHOLE;
    }
    // In thousandths, a rise of a centimetre in each decimetre is a slope of 100.
    let (rise, length) = (100 * u128::from(rise), u128::from(length));
    for pair in SLOPE_FACTORS.windows(2) {
        let [(from, low), (to, high)] = [pair[0], pair[1]].map(|(s, f)| (u128::from(s), f));
        if rise <= to * length {
            let part = u128::from(high - low) * (rise - from * length);
            return low + nearest(part, (to - from) * length) as u32;
        }
    }
    SLOPE_FACTORS[SLOPE_FACTORS.len() - 1].1
}

/// The height, in centimetres, of the cell that holds `p`, or of the cell nearest to it if `p` is
/// beyond the grid, as a point on the north or east edge of the plane can be.
fn height_at(heights: &HeightGrid, p: Point) -> i32 {
    let origin = heights.origin();
    let cell = |at: i32, origin: i32, count: u32| {
        let cell = (i64::from(at) - i64::from(origin)).div_euclid(CELL_SIZE.into());
        cell.clamp(0, i64::from(count) - 1) as u32
    };
    let column = cell(p.x, origin.x, heights.columns());
    let row = cell(p.y, origin.y, heights.rows());
    heights
        .height(column, row)
        .expect("the cell is in the grid")
}

/// A walk along a line, for finding points at offsets that never fall without going over the line
/// again for each.
pub(super) struct Walk<'a> {
    /// The line from the start of the piece that the walk has reached.
    line: &'a [Point],
    /// The length of the pieces before that.
    passed: u64,
}

impl<'a> Walk<'a> {
    pub fn new(line: &'a [Point]) -> Self {
        Self { line, passed: 0 }
    }

    /// The point at `offset` along the line, to the nearest decimetre on each axis, or its last
    /// point if it is no longer than that. `offset` is no less than those asked for before.
    pub fn point_at(&mut self, offset: u64) -> Point {
        while let [a, b, ..] = *self.line {
            let length = piece_length(a, b);
            let left = offset - self.passed;
            if left < length {
                let (left, length) = (left as i64, length as i64);
                let between = |a: i32, b: i32| {
                    let along = 2 * (i64::from(b) - i64::from(a)) * left + length;
                    a + along.div_euclid(2 * length) as i32
                };
                return Point::new(between(a.x, b.x), between(a.y, b.y));
            }
            self.passed += length;
            self.line = &self.line[1..];
        }
        *self
            .line
            .last()
            .expect("a segment's line has two points or more")
    }
}

/// The point at `offset` along `line`, as [`Walk::point_at`] finds it.
pub(super) fn point_along(line: &[Point], offset: u64) -> Point {
    Walk::new(line).point_at(offset)
}

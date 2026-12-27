//! How long a day is light, by the rule of a ruleset.
//!
//! The sums are in integers, with a table of sines, so that a day is as long on every system. They
//! come within a few minutes of an almanac's from the first century to the present. The sun is taken
//! to move as it does now, though the point of its path at which it is nearest has moved since.

use super::super::calendar::Calendar;
use super::{Daylight, MINUTES_IN_A_DAY, WorkingTime};

/// What stands for 1 in a sine.
const ONE: i64 = 1_000_000_000;

/// The sines of the whole degrees from 0 to 90, in [`ONE`]ths.
const SINES: [i64; 91] = [
    0,
    17_452_406,
    34_899_497,
    52_335_956,
    69_756_474,
    87_155_743,
    104_528_463,
    121_869_343,
    139_173_101,
    156_434_465,
    173_648_178,
    190_808_995,
    207_911_691,
    224_951_054,
    241_921_896,
    258_819_045,
    275_637_356,
    292_371_705,
    309_016_994,
    325_568_154,
    342_020_143,
    358_367_950,
    374_606_593,
    390_731_128,
    406_736_643,
    422_618_262,
    438_371_147,
    453_990_500,
    469_471_563,
    484_809_620,
    500_000_000,
    515_038_075,
    529_919_264,
    544_639_035,
    559_192_903,
    573_576_436,
    587_785_252,
    601_815_023,
    615_661_475,
    629_320_391,
    642_787_610,
    656_059_029,
    669_130_606,
    681_998_360,
    694_658_370,
    707_106_781,
    719_339_800,
    731_353_702,
    743_144_825,
    754_709_580,
    766_044_443,
    777_145_961,
    788_010_754,
    798_635_510,
    809_016_994,
    819_152_044,
    829_037_573,
    838_670_568,
    848_048_096,
    857_167_301,
    866_025_404,
    874_619_707,
    882_947_593,
    891_006_524,
    898_794_046,
    906_307_787,
    913_545_458,
    920_504_853,
    927_183_855,
    933_580_426,
    939_692_621,
    945_518_576,
    951_056_516,
    956_304_756,
    961_261_696,
    965_925_826,
    970_295_726,
    974_370_065,
    978_147_601,
    981_627_183,
    984_807_753,
    987_688_341,
    990_268_069,
    992_546_152,
    994_521_895,
    996_194_698,
    997_564_050,
    998_629_535,
    999_390_827,
    999_847_695,
    1_000_000_000,
];

/// The thousandths of a degree in a right angle.
const RIGHT_ANGLE: i64 = 90_000;

/// How far the equator is tilted from the path of the sun, in thousandths of a degree.
const TILT: i64 = 23_440;

/// How far below the horizon the centre of the sun is when its edge rises or sets, in thousandths of
/// a degree. The air bends its light, and the sun is half a degree across.
const SET: i64 = 833;

/// A latitude, in tenths of a degree, negative in the south.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Latitude(i16);

impl Latitude {
    /// A latitude in tenths of a degree, or `None` if that is beyond a pole.
    #[must_use]
    pub fn from_tenths(tenths: i16) -> Option<Self> {
        (-900..=900).contains(&tenths).then_some(Self(tenths))
    }

    /// Its tenths of a degree.
    #[must_use]
    pub fn tenths(self) -> i16 {
        self.0
    }

    /// The minutes from sunrise to sunset on `day`, a number of days from 1 January 1970 in the
    /// modern calendar. It is 0 on a day on which the sun does not rise, and 1440 on one on which it
    /// does not set.
    #[must_use]
    pub fn daylight(self, day: i64) -> u32 {
        // The sine and the cosine of the sun's height over the equator.
        let height = sine(TILT) * sine(sun(day)) / ONE;
        let across = (ONE * ONE - height * height).isqrt();
        let latitude = i64::from(self.0) * 100;
        // The cosine of the angle by which the earth turns from noon to sunset is `noon / turn`.
        let noon = -sine(SET) * ONE - sine(latitude) * height;
        let turn = cosine(latitude) * across;
        if noon >= turn {
            return 0;
        }
        if noon <= -turn {
            return MINUTES_IN_A_DAY;
        }
        let angle = RIGHT_ANGLE - arcsine(noon / (turn / ONE));
        // The earth turns by a degree in 4 minutes, and the afternoon is half of the day.
        let minutes = u32::try_from((angle * 8 + 500) / 1000);
        minutes.expect("the angle is from 0 to two right angles")
    }
}

impl WorkingTime {
    /// The minutes for which `day` is light, by the ruleset's rule. The day is a number of days from
    /// 1 January 1970 in the modern calendar.
    ///
    /// It is `None` if the rule needs a latitude and there is none, or if the year of the ruleset's
    /// calendar is not the modern one.
    #[must_use]
    pub fn daylight_on(
        &self,
        calendar: &Calendar,
        latitude: Option<Latitude>,
        day: i64,
    ) -> Option<u32> {
        let month = calendar.modern_month_of(day)?;
        match &self.daylight {
            Daylight::Latitude {} => Some(latitude?.daylight(day)),
            Daylight::Table { months } => Some(months.get(month)?.get()),
        }
    }
}

/// How far round its path the sun is at noon of `day`, from where it is at the spring equinox, in
/// thousandths of a degree.
fn sun(day: i64) -> i64 {
    // 1 January 2000, the ten-thousandths of a day in a year of the seasons, and where the sun would
    // be on that day if it moved evenly.
    const EPOCH: i64 = 10_957;
    const YEAR: i64 = 3_652_422;
    const AT_EPOCH: i64 = 280_460;
    /// Where it is when it is nearest, and moves fastest.
    const NEAREST: i64 = 282_940;
    // The sun is in the same place again after as many days as the year has ten-thousandths of a day.
    let days = (day - EPOCH).rem_euclid(YEAR);
    let even = AT_EPOCH + days * 3_600_000_000 / YEAR;
    even + 1_915 * sine(even - NEAREST) / ONE
}

/// The sine of an angle in thousandths of a degree, in [`ONE`]ths.
fn sine(angle: i64) -> i64 {
    let angle = angle.rem_euclid(4 * RIGHT_ANGLE);
    if angle >= 2 * RIGHT_ANGLE {
        return -sine(angle - 2 * RIGHT_ANGLE);
    }
    let angle = angle.min(2 * RIGHT_ANGLE - angle);
    let (degrees, rest) = (angle / 1000, angle % 1000);
    let at = |degrees: i64| {
        let degrees = usize::try_from(degrees).expect("an angle is not negative");
        SINES.get(degrees).copied().unwrap_or(ONE)
    };
    let below = at(degrees);
    below + (at(degrees + 1) - below) * rest / 1000
}

fn cosine(angle: i64) -> i64 {
    sine(angle + RIGHT_ANGLE)
}

/// The angle in thousandths of a degree, from a right angle below nothing to one above, whose sine is
/// `sine`, which is from -[`ONE`] to [`ONE`].
fn arcsine(sine: i64) -> i64 {
    if sine < 0 {
        return -arcsine(-sine);
    }
    // The first degree whose sine is more, so the one before it is no more.
    let above = SINES.partition_point(|&of| of <= sine);
    let Some(&over) = SINES.get(above) else {
        return RIGHT_ANGLE;
    };
    let below = SINES[above - 1];
    let degrees = i64::try_from(above - 1).expect("there are 91 of them");
    degrees * 1000 + (sine - below) * 1000 / (over - below)
}

#[cfg(test)]
mod tests;

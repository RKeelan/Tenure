//! The scale, the page and the scale bar.
//!
//! A sheet is drawn at a stated scale, 1:N, so that 1 mm on paper is N mm on the ground. The page
//! is a whole number of millimetres on each side: a margin, the map, a footer for the scale bar
//! and the key, and a margin again.

use crate::svg::{Mm, P};

/// The margin around the page, in millimetres on paper.
pub const MARGIN_MM: u32 = 10;
/// The height of the footer below the map, in millimetres on paper.
pub const FOOTER_MM: u32 = 25;
/// The narrowest the map is drawn, in millimetres on paper, so that the footer fits beneath it.
pub const MIN_MAP_WIDTH_MM: u32 = 120;
/// The shortest the map is drawn, in millimetres on paper.
pub const MIN_MAP_HEIGHT_MM: u32 = 40;
/// The largest a page may be on either side, in millimetres on paper: a kilometre.
pub const MAX_PAGE_MM: u32 = 1_000_000;
/// The longest a scale bar is drawn, in millimetres on paper.
pub const MAX_SCALE_BAR_MM: u64 = 50;

/// The denominator N of a scale 1:N.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale(u32);

impl Scale {
    /// The largest scale, 1:100.
    pub const MIN_DENOMINATOR: u32 = 100;
    /// The smallest scale, 1:1,000,000.
    pub const MAX_DENOMINATOR: u32 = 1_000_000;
    /// The scale sheets are drawn at unless another is asked for, 1:1000.
    pub const DEFAULT: Scale = Scale(1000);

    /// The scale 1:`denominator`, if it is within the supported range.
    #[must_use]
    pub fn new(denominator: u32) -> Option<Self> {
        (Self::MIN_DENOMINATOR..=Self::MAX_DENOMINATOR)
            .contains(&denominator)
            .then_some(Self(denominator))
    }

    /// N, of the scale 1:N.
    #[must_use]
    pub const fn denominator(self) -> u32 {
        self.0
    }

    /// The length on the ground of `hundredths` hundredths of a millimetre on paper, to the
    /// nearest millimetre.
    #[must_use]
    pub fn paper(self, hundredths: i64) -> Mm {
        Mm((hundredths * i64::from(self.0) + 50).div_euclid(100))
    }

    /// The length of the scale bar, in metres on the ground: the longest of 1, 2 and 5 times a
    /// power of ten metres that is no longer than [`MAX_SCALE_BAR_MM`] on paper.
    #[must_use]
    pub fn scale_bar_metres(self) -> u64 {
        // A bar of L m is L × 1000 / N mm on paper, so it fits if L × 1000 ≤ MAX × N.
        let limit = MAX_SCALE_BAR_MM * u64::from(self.0);
        let mut best = 1;
        let mut power = 1;
        while power * 1000 <= limit {
            for digit in [1, 2, 5] {
                if digit * power * 1000 <= limit {
                    best = digit * power;
                }
            }
            power *= 10;
        }
        best
    }
}

/// The number of equal parts a scale bar of `metres` is divided into: 4 for a length that starts
/// with a 2, and 5 otherwise, so that each part is a round length.
#[must_use]
pub fn scale_bar_divisions(metres: u64) -> u64 {
    let mut leading = metres;
    while leading >= 10 {
        leading /= 10;
    }
    if leading == 2 { 4 } else { 5 }
}

/// A length on the ground in metres, written for a scale bar: in metres below a kilometre and in
/// kilometres from one.
#[must_use]
pub fn metres_label(metres: u64) -> String {
    if metres >= 1000 && metres.is_multiple_of(1000) {
        format!("{} km", metres / 1000)
    } else {
        format!("{metres} m")
    }
}

/// The rectangle on the plane that the features drawn on a sheet cover, in millimetres on the
/// ground.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bounds(Option<(P, P)>);

impl Bounds {
    /// Extends the bounds to cover a disc of radius `r` about `p`.
    pub fn add(&mut self, p: P, r: Mm) {
        let lo = P::new(p.x.0 - r.0, p.y.0 - r.0);
        let hi = P::new(p.x.0 + r.0, p.y.0 + r.0);
        self.0 = Some(match self.0 {
            None => (lo, hi),
            Some((min, max)) => (
                P::new(min.x.0.min(lo.x.0), min.y.0.min(lo.y.0)),
                P::new(max.x.0.max(hi.x.0), max.y.0.max(hi.y.0)),
            ),
        });
    }

    /// Extends the bounds to cover every point of `points`, widened by `r`.
    pub fn add_all(&mut self, points: &[P], r: Mm) {
        for &p in points {
            self.add(p, r);
        }
    }
}

/// The page a city would need at a scale is larger than [`MAX_PAGE_MM`] on a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageTooLarge {
    /// The scale.
    pub scale: Scale,
    /// The page's width the city would need, in millimetres on paper.
    pub width_mm: u64,
    /// The page's height the city would need, in millimetres on paper.
    pub height_mm: u64,
}

impl std::fmt::Display for PageTooLarge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "at 1:{} the page would be {} mm by {} mm, larger than {} mm on a side; draw at a \
             smaller scale",
            self.scale.denominator(),
            self.width_mm,
            self.height_mm,
            MAX_PAGE_MM
        )
    }
}

impl std::error::Error for PageTooLarge {}

/// The layout of a sheet: its scale, its size on paper and where the map and the footer lie on
/// the plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    /// The scale.
    pub scale: Scale,
    /// The page's width, in millimetres on paper.
    pub width_mm: u32,
    /// The page's height, in millimetres on paper.
    pub height_mm: u32,
    /// The map's width, in millimetres on paper.
    pub map_width_mm: u32,
    /// The map's height, in millimetres on paper.
    pub map_height_mm: u32,
    /// The top-left corner of the map on the plane, in millimetres on the ground.
    pub map_top_left: P,
}

impl Page {
    /// The page that draws `bounds` at `scale`: the map is the bounds rounded up to whole
    /// millimetres on paper, and no smaller than [`MIN_MAP_WIDTH_MM`] by [`MIN_MAP_HEIGHT_MM`],
    /// with the bounds centred in it to the nearest millimetre on the ground. Empty bounds are
    /// taken as the origin.
    ///
    /// # Errors
    ///
    /// [`PageTooLarge`] if the page would be larger than [`MAX_PAGE_MM`] on either side.
    pub fn fit(bounds: Bounds, scale: Scale) -> Result<Self, PageTooLarge> {
        let (min, max) = bounds.0.unwrap_or((P::new(0, 0), P::new(0, 0)));
        let n = i128::from(scale.denominator());
        // The bounds are within the range of i64 millimetres; their size and every product
        // below are computed in i128, so nothing overflows before the size is checked.
        let width = i128::from(max.x.0) - i128::from(min.x.0);
        let height = i128::from(max.y.0) - i128::from(min.y.0);
        let paper = |ground: i128, least: u32| ((ground + n - 1) / n).max(i128::from(least));
        let (map_width, map_height) = (
            paper(width, MIN_MAP_WIDTH_MM),
            paper(height, MIN_MAP_HEIGHT_MM),
        );
        let page_width = map_width + i128::from(2 * MARGIN_MM);
        let page_height = map_height + i128::from(2 * MARGIN_MM + FOOTER_MM);
        let fits = |mm: i128| u32::try_from(mm).is_ok_and(|mm| mm <= MAX_PAGE_MM);
        if !fits(page_width) || !fits(page_height) {
            let saturate = |mm: i128| u64::try_from(mm).unwrap_or(u64::MAX);
            return Err(PageTooLarge {
                scale,
                width_mm: saturate(page_width),
                height_mm: saturate(page_height),
            });
        }
        let narrow = |mm: i128| u32::try_from(mm).expect("the page is checked to fit");
        // The page fits, so the map is at most 10^6 mm at 1:10^6 on a side, 10^12 mm on the
        // ground, and the centred corner is within the range of i64.
        let wide = |mm: i128| i64::try_from(mm).expect("the page is checked to fit");
        Ok(Self {
            scale,
            width_mm: narrow(page_width),
            height_mm: narrow(page_height),
            map_width_mm: narrow(map_width),
            map_height_mm: narrow(map_height),
            map_top_left: P::new(
                wide(i128::from(min.x.0) - (map_width * n - width).div_euclid(2)),
                wide(i128::from(max.y.0) + (map_height * n - height).div_euclid(2)),
            ),
        })
    }

    /// `mm` millimetres on paper, as a length on the ground.
    #[must_use]
    pub fn mm(&self, mm: u32) -> Mm {
        Mm(i64::from(mm) * i64::from(self.scale.denominator()))
    }

    /// The top-left corner of the page on the plane.
    #[must_use]
    pub fn top_left(&self) -> P {
        let margin = self.mm(MARGIN_MM).0;
        self.map_top_left.offset(-margin, margin)
    }

    /// The page's width and height on the ground.
    #[must_use]
    pub fn size(&self) -> (Mm, Mm) {
        (self.mm(self.width_mm), self.mm(self.height_mm))
    }

    /// The map's width and height on the ground.
    #[must_use]
    pub fn map_size(&self) -> (Mm, Mm) {
        (self.mm(self.map_width_mm), self.mm(self.map_height_mm))
    }

    /// The point `right` millimetres right of and `down` millimetres below the top-left corner of
    /// the footer, which is the bottom-left corner of the map, measured on paper in hundredths of
    /// a millimetre.
    #[must_use]
    pub fn footer(&self, right: i64, down: i64) -> P {
        let top = self.map_top_left.y.0 - self.mm(self.map_height_mm).0;
        P::new(
            self.map_top_left.x.0 + self.scale.paper(right).0,
            top - self.scale.paper(down).0,
        )
    }
}

#[cfg(test)]
mod tests {
    use tenure_core::geom::Point;

    use super::*;

    #[test]
    fn scales_outside_the_range_are_refused() {
        assert_eq!(Scale::new(99), None);
        assert_eq!(Scale::new(100).map(Scale::denominator), Some(100));
        assert_eq!(
            Scale::new(1_000_000).map(Scale::denominator),
            Some(1_000_000)
        );
        assert_eq!(Scale::new(1_000_001), None);
    }

    #[test]
    fn the_scale_bar_is_the_longest_round_length_that_fits() {
        let bar = |n| Scale::new(n).unwrap().scale_bar_metres();
        // 50 mm on paper is N / 20 m on the ground.
        assert_eq!(bar(100), 5);
        assert_eq!(bar(1000), 50);
        assert_eq!(bar(1250), 50);
        assert_eq!(bar(2500), 100);
        assert_eq!(bar(4000), 200);
        assert_eq!(bar(5000), 200);
        assert_eq!(bar(10_000), 500);
        assert_eq!(bar(20_000), 1000);
        assert_eq!(bar(1_000_000), 50_000);
    }

    #[test]
    fn scale_bars_divide_into_round_parts() {
        assert_eq!(scale_bar_divisions(5), 5);
        assert_eq!(scale_bar_divisions(10), 5);
        assert_eq!(scale_bar_divisions(200), 4);
        assert_eq!(scale_bar_divisions(50_000), 5);
        assert_eq!(metres_label(50), "50 m");
        assert_eq!(metres_label(500), "500 m");
        assert_eq!(metres_label(2000), "2 km");
    }

    #[test]
    fn paper_lengths_round_to_the_nearest_millimetre_on_the_ground() {
        let scale = Scale::new(1250).unwrap();
        assert_eq!(scale.paper(100), Mm(1250));
        assert_eq!(scale.paper(25), Mm(313));
        assert_eq!(scale.paper(-25), Mm(-312));
    }

    #[test]
    fn the_page_rounds_the_map_up_to_whole_millimetres_and_centres_it() {
        let mut bounds = Bounds::default();
        // 200.05 m by 150 m: at 1:1000, 200.05 mm by 150 mm, so the map is 201 mm by 150 mm.
        bounds.add(P::new(0, 0), Mm(0));
        bounds.add(P::new(200_050, 150_000), Mm(0));
        let page = Page::fit(bounds, Scale::DEFAULT).unwrap();
        assert_eq!((page.map_width_mm, page.map_height_mm), (201, 150));
        assert_eq!((page.width_mm, page.height_mm), (221, 195));
        // 950 mm of ground to spare across, 475 on each side.
        assert_eq!(page.map_top_left, P::new(-475, 150_000));
        assert_eq!(page.top_left(), P::new(-10_475, 160_000));
        assert_eq!(page.size(), (Mm(221_000), Mm(195_000)));
        assert_eq!(page.footer(0, 0), P::new(-475, 0));
        assert_eq!(page.footer(100, 200), P::new(525, -2000));
    }

    #[test]
    fn a_small_or_empty_map_takes_the_least_size() {
        let page = Page::fit(Bounds::default(), Scale::DEFAULT).unwrap();
        assert_eq!((page.map_width_mm, page.map_height_mm), (120, 40));
        assert_eq!((page.width_mm, page.height_mm), (140, 85));
        assert_eq!(page.map_top_left, P::new(-60_000, 20_000));
    }

    #[test]
    fn a_page_larger_than_a_kilometre_is_refused() {
        // The whole range of decimetre coordinates, at 1:100.
        let mut bounds = Bounds::default();
        bounds.add(P::from(Point::new(i32::MIN, i32::MIN)), Mm(0));
        bounds.add(P::from(Point::new(i32::MAX, i32::MAX)), Mm(0));
        let scale = Scale::new(100).unwrap();
        let error = Page::fit(bounds, scale).unwrap_err();
        // 2^32 - 1 dm is 429,496,729,500 mm, 4,294,967,295 mm on paper at 1:100.
        assert_eq!(
            error,
            PageTooLarge {
                scale,
                width_mm: 4_294_967_315,
                height_mm: 4_294_967_340,
            }
        );
        assert_eq!(
            error.to_string(),
            "at 1:100 the page would be 4294967315 mm by 4294967340 mm, larger than 1000000 mm \
             on a side; draw at a smaller scale"
        );
        // A page of exactly a kilometre fits; a millimetre more does not.
        let mut bounds = Bounds::default();
        bounds.add(P::new(0, 0), Mm(0));
        bounds.add(P::new(99_998_000, 0), Mm(0));
        assert_eq!(Page::fit(bounds, scale).unwrap().width_mm, MAX_PAGE_MM);
        bounds.add(P::new(99_998_001, 0), Mm(0));
        assert!(Page::fit(bounds, scale).is_err());
        // Bounds beyond the range of a decimetre coordinate do not overflow.
        let mut bounds = Bounds::default();
        bounds.add(P::new(i64::MIN / 2, 0), Mm(0));
        bounds.add(P::new(i64::MAX / 2, 0), Mm(0));
        assert!(Page::fit(bounds, Scale::new(1_000_000).unwrap()).is_err());
    }
}

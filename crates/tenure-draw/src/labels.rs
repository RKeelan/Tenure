//! Placing the review sheet's labels so that they don't overlap.
//!
//! Each label has a usual place beside the feature it names. The labels whose usual places are free
//! go there first. Each of the others then goes to the nearest free place of a fixed pattern around
//! its usual place, with a line back to its feature that ends in a dot.

use std::collections::BTreeMap;

use crate::page::Page;
use crate::svg::{Mm, P};

/// The size of the type, in hundredths of a millimetre on paper.
pub const TYPE: i64 = 180;
/// The width of the halo's stroke, half of which is outside the letters, in hundredths of a
/// millimetre on paper.
pub const HALO: i64 = 50;
/// The width allowed for each character: 0.6 of the type's size. It is an estimate, since the
/// viewer chooses the font.
const CHARACTER: i64 = TYPE * 6 / 10;
/// How far the letters go below the baseline: a quarter of the type's size.
const DESCENT: i64 = TYPE / 4;
/// The radius of the dot at the feature's end of a line, in hundredths of a millimetre on paper.
pub const DOT: i64 = 25;
/// The furthest that a label is moved, in hundredths of a millimetre on paper.
const FURTHEST: i64 = 2000;

/// The usual place of a label, by what it names.
pub enum Anchor {
    /// Centred on the point.
    Centre(P),
    /// Centred one line above the point, clear of a label centred on it.
    LineAbove(P),
    /// Centred just above a point feature, drawn as a disc of the radius given.
    Above(P, Mm),
    /// Centred just below a point feature, drawn as a disc of the radius given, where a street node
    /// may already be labelled above.
    Below(P, Mm),
    /// Starting just inside the top-left corner of the box that bounds an area.
    Corner(Vec<P>),
}

/// Where a label is drawn.
pub struct Placed {
    /// The point its baseline starts from, or is centred on.
    pub at: P,
    /// Whether the baseline starts from the point, rather than being centred on it.
    pub starts: bool,
    /// The line from the point it labels to its edge, if it was moved and does not cover the point.
    pub line: Option<[P; 2]>,
}

/// The box a label covers, with its halo.
#[derive(Clone, Copy)]
struct Extent {
    left: i64,
    right: i64,
    bottom: i64,
    top: i64,
}

impl Extent {
    /// The square that bounds a disc.
    fn disc(centre: P, radius: i64) -> Self {
        Self {
            left: centre.x.0 - radius,
            right: centre.x.0 + radius,
            bottom: centre.y.0 - radius,
            top: centre.y.0 + radius,
        }
    }

    /// The least offset that brings it within `outer`, or to its left edge if it is wider.
    fn shift_into(self, outer: &Self) -> (i64, i64) {
        (
            (outer.right - self.right)
                .min(0)
                .max(outer.left - self.left),
            (outer.top - self.top)
                .min(0)
                .max(outer.bottom - self.bottom),
        )
    }

    fn offset(self, (dx, dy): (i64, i64)) -> Self {
        Self {
            left: self.left + dx,
            right: self.right + dx,
            bottom: self.bottom + dy,
            top: self.top + dy,
        }
    }

    /// Whether the two have more than an edge in common.
    fn overlaps(&self, other: &Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.bottom < other.top
            && other.bottom < self.top
    }

    fn within(&self, outer: &Self) -> bool {
        outer.left <= self.left
            && self.right <= outer.right
            && outer.bottom <= self.bottom
            && self.top <= outer.top
    }

    /// The point of the box nearest to `p`.
    fn nearest(&self, p: P) -> P {
        P::new(
            p.x.0.clamp(self.left, self.right),
            p.y.0.clamp(self.bottom, self.top),
        )
    }
}

/// The usual place of a label.
struct Usual {
    /// The point its baseline starts from, or is centred on.
    at: P,
    /// Whether the baseline starts from the point, rather than being centred on it.
    starts: bool,
    /// The box it covers.
    extent: Extent,
    /// The point it labels.
    point: P,
    /// Whether it was moved to bring it within the map.
    moved: bool,
}

/// Boxes, by the cells of a grid that each covers.
struct Grid {
    /// The height of a cell, that of a label. A cell is ten times as wide, about the size of a label.
    height: i64,
    /// The boxes in each cell, with the index of the label that each belongs to.
    cells: BTreeMap<(i64, i64), Vec<(usize, Extent)>>,
}

impl Grid {
    fn new(height: i64) -> Self {
        Self {
            height,
            cells: BTreeMap::new(),
        }
    }

    fn cells(&self, extent: &Extent) -> impl Iterator<Item = (i64, i64)> + use<> {
        let (width, height) = (self.height * 10, self.height);
        let columns = extent.left.div_euclid(width)..=extent.right.div_euclid(width);
        let rows = extent.bottom.div_euclid(height)..=extent.top.div_euclid(height);
        columns.flat_map(move |column| rows.clone().map(move |row| (column, row)))
    }

    fn add(&mut self, label: usize, extent: Extent) {
        for cell in self.cells(&extent) {
            self.cells.entry(cell).or_default().push((label, extent));
        }
    }

    /// The labels whose boxes overlap `extent`.
    fn overlapping(&self, extent: Extent) -> impl Iterator<Item = usize> + '_ {
        self.cells(&extent)
            .filter_map(move |cell| self.cells.get(&cell))
            .flatten()
            .filter(move |(_, other)| extent.overlaps(other))
            .map(|&(label, _)| label)
    }
}

/// Places labels clear of each other and of the point features.
pub struct Placer {
    page: Page,
    map: Extent,
    sheet: Extent,
    /// The height of a label with its halo.
    height: i64,
    /// The offsets at which a place is looked for, from the nearest to the furthest.
    offsets: Vec<(i64, i64)>,
    /// The number of labels that had no free place.
    pub overlapping: usize,
}

impl Placer {
    #[must_use]
    pub fn new(page: Page) -> Self {
        let height = page.scale.paper(TYPE + HALO).0;
        let furthest = page.scale.paper(FURTHEST).0;
        let rectangle = |top_left: P, (width, depth): (Mm, Mm)| Extent {
            left: top_left.x.0,
            right: top_left.x.0 + width.0,
            bottom: top_left.y.0 - depth.0,
            top: top_left.y.0,
        };

        // Half a line apart, rounded up so that two steps clear a line.
        let step = (height + 1) / 2;
        let steps = furthest / step;
        let mut offsets = Vec::new();
        for row in -steps..=steps {
            for column in -steps..=steps {
                let (dx, dy) = (column * step, row * step);
                if dx * dx + dy * dy <= furthest * furthest {
                    offsets.push((dx, dy));
                }
            }
        }
        offsets.sort_by_key(|&(dx, dy)| (dx * dx + dy * dy, dy, dx));

        Self {
            page,
            map: rectangle(page.map_top_left, page.map_size()),
            sheet: rectangle(page.top_left(), page.size()),
            height,
            offsets,
            overlapping: 0,
        }
    }

    fn paper(&self, hundredths: i64) -> i64 {
        self.page.scale.paper(hundredths).0
    }

    /// Places labels, each a text and what it names. Each goes to its usual place if that is clear of
    /// the point features and of the labels before it there. The others then go one after another to
    /// the nearest free place within the map, clear of the ends of the others' lines if there is one
    /// that is, or to their usual places after all if none is free.
    pub fn place(&mut self, labels: &[(&str, &Anchor)]) -> Vec<Placed> {
        let usual: Vec<Usual> = labels
            .iter()
            .map(|(text, anchor)| self.usual(text, anchor))
            .collect();
        let mut taken = Grid::new(self.height);
        for (label, (_, anchor)) in labels.iter().enumerate() {
            if let Anchor::Above(p, radius) | Anchor::Below(p, radius) = anchor {
                taken.add(label, Extent::disc(*p, radius.0));
            }
        }

        let mut ends = Grid::new(self.height);
        let mut waiting = Vec::new();
        for (label, usual) in usual.iter().enumerate() {
            if taken.overlapping(usual.extent).next().is_none() {
                taken.add(label, usual.extent);
            } else {
                ends.add(label, Extent::disc(usual.point, self.paper(DOT)));
                waiting.push(label);
            }
        }

        let mut offsets = vec![(0, 0); labels.len()];
        for label in waiting {
            let extent = usual[label].extent;
            let free = |offset: &(i64, i64)| {
                let extent = extent.offset(*offset);
                extent.within(&self.map) && taken.overlapping(extent).next().is_none()
            };
            let clear = |offset: &(i64, i64)| {
                let mut near = ends.overlapping(extent.offset(*offset));
                free(offset) && near.all(|other| other == label)
            };
            let place = self.offsets.iter().find(|offset| clear(offset));
            let place = place.or_else(|| self.offsets.iter().find(|offset| free(offset)));
            if let Some(&offset) = place {
                offsets[label] = offset;
            } else {
                self.overlapping += 1;
            }
            taken.add(label, extent.offset(offsets[label]));
        }

        usual
            .into_iter()
            .zip(offsets)
            .map(|(usual, offset)| {
                let point = usual.point;
                let nearest = usual.extent.offset(offset).nearest(point);
                let moved = usual.moved || offset != (0, 0);
                Placed {
                    at: usual.at.offset(offset.0, offset.1),
                    starts: usual.starts,
                    line: (moved && nearest != point).then_some([point, nearest]),
                }
            })
            .collect()
    }

    /// The usual place of the label `text`, moved within the map if part of it would be outside.
    fn usual(&self, text: &str, anchor: &Anchor) -> Usual {
        // The baseline sits about a third of the type's height below the middle of the text.
        let drop = self.paper(60);
        let inset = self.paper(100);
        let below = self.paper(DESCENT + HALO / 2);
        let (at, starts, point) = match anchor {
            Anchor::Centre(p) => (p.offset(0, -drop), false, *p),
            Anchor::LineAbove(p) => (p.offset(0, self.paper(250) - drop), false, *p),
            // The box touches the disc.
            Anchor::Above(p, radius) => (p.offset(0, radius.0 + below), false, *p),
            Anchor::Below(p, radius) => {
                let at = p.offset(0, below - radius.0 - self.height);
                (at, false, *p)
            }
            Anchor::Corner(ring) => {
                let min_x = ring.iter().map(|p| p.x.0).min().unwrap_or(0);
                let max_y = ring.iter().map(|p| p.y.0).max().unwrap_or(0);
                let corner = P::new(min_x + inset, max_y - inset);
                // The corner of the box can be outside the ring, so the label is of a vertex.
                let nearest = ring.iter().copied().min_by_key(|p| {
                    let (dx, dy) = (p.x.0 - corner.x.0, p.y.0 - corner.y.0);
                    i128::from(dx).pow(2) + i128::from(dy).pow(2)
                });
                let at = corner.offset(0, -self.paper(TYPE));
                (at, true, nearest.unwrap_or(corner))
            }
        };

        let characters = i64::try_from(text.chars().count()).expect("a label is short");
        let width = self.paper(characters * CHARACTER);
        let left = if starts { at.x.0 } else { at.x.0 - width / 2 };
        let halo = self.paper(HALO / 2);
        let bottom = at.y.0 - below;
        let extent = Extent {
            left: left - halo,
            right: left + width + halo,
            bottom,
            top: bottom + self.height,
        };
        // A label wider than the map can still fit on the sheet.
        let (dx, dy) = extent.shift_into(&self.map);
        let (sheet_dx, _) = extent.offset((dx, dy)).shift_into(&self.sheet);
        let (dx, dy) = (dx + sheet_dx, dy);
        Usual {
            at: at.offset(dx, dy),
            starts,
            extent: extent.offset((dx, dy)),
            point,
            moved: (dx, dy) != (0, 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::{Bounds, Scale};

    /// A placer on a map 120 m by 40 m about the origin.
    fn placer() -> Placer {
        Placer::new(Page::fit(Bounds::default(), Scale::DEFAULT).unwrap())
    }

    #[test]
    fn a_label_stays_at_its_usual_place_if_it_is_free() {
        let mut placer = placer();
        let (house, lot) = (
            Anchor::Centre(P::new(0, 0)),
            Anchor::Centre(P::new(0, 2300)),
        );
        let placed = placer.place(&[("a-house", &house), ("a-lot", &lot)]);
        assert_eq!(placed[0].at, P::new(0, -600));
        assert_eq!(placed[1].at, P::new(0, 1700));
        assert!(placed.iter().all(|label| label.line.is_none()));
        assert_eq!(placer.overlapping, 0);
    }

    #[test]
    fn a_label_moves_to_the_nearest_free_place_with_a_line_back() {
        let mut placer = placer();
        let well = ("a-well", &Anchor::Above(P::new(0, 0), Mm(600)));
        let placed = placer.place(&[well, well, well]);
        // Its box is 0.7 m below the baseline and touches the disc.
        assert_eq!((placed[0].at, placed[0].line), (P::new(0, 1300), None));
        assert_eq!(placed[1].at, P::new(0, 3600));
        assert_eq!(placed[1].line, Some([P::new(0, 0), P::new(0, 2900)]));
        // Two lines down, as anything less would cover part of the disc.
        assert_eq!(placed[2].at, P::new(0, -3300));
        assert_eq!(placed[2].line, Some([P::new(0, 0), P::new(0, -1700)]));
        assert_eq!(placer.overlapping, 0);
    }

    #[test]
    fn the_lower_of_two_places_equally_near_is_taken() {
        let mut placer = placer();
        let house = Anchor::Centre(P::new(0, 0));
        let placed = placer.place(&[("a-house", &house), ("b-house", &house)]);
        assert_eq!(placed[1].at, P::new(0, -2900));
        assert_eq!(placed[1].line, Some([P::new(0, 0), P::new(0, -1300)]));
    }

    #[test]
    fn the_line_of_a_lot_ends_at_its_centre() {
        let mut placer = placer();
        let lot = ("a-lot", &Anchor::LineAbove(P::new(0, 0)));
        let placed = placer.place(&[lot, lot, lot]);
        assert_eq!((placed[0].at, placed[0].line), (P::new(0, 1900), None));
        // A line up, and a line down to the left of the centre, where the lines end.
        assert_eq!(placed[1].at, P::new(0, 4200));
        assert_eq!(placed[1].line, Some([P::new(0, 0), P::new(0, 3500)]));
        assert_eq!(placed[2].at, P::new(-3450, -400));
        assert_eq!(placed[2].line, Some([P::new(0, 0), P::new(-500, 0)]));
    }

    #[test]
    fn the_line_of_a_block_ends_on_its_edge() {
        let mut placer = placer();
        // The corner of its box, at (-20000, 15000), is far outside it.
        let ring = [(0, 15_000), (20_000, 0), (0, -15_000), (-20_000, 4000)];
        let block = Anchor::Corner(ring.map(|(x, y)| P::new(x, y)).to_vec());
        let placed = placer.place(&[("a-block", &block), ("b-block", &block)]);
        assert_eq!(placed[0].line, None);
        let [end, _] = placed[1].line.unwrap();
        assert_eq!(end, P::new(-20_000, 4000));
    }

    #[test]
    fn a_label_keeps_clear_of_the_ends_of_other_lines_if_it_can() {
        let mut placer = placer();
        let (house, yard) = (
            Anchor::Centre(P::new(0, -600)),
            Anchor::Centre(P::new(0, 4000)),
        );
        // The barn is between the two, and its label has to move because it would cover the well.
        let barn = Anchor::Centre(P::new(0, 1700));
        let well = Anchor::Below(P::new(8000, 1700), Mm(600));
        let placed = placer.place(&[
            ("a-house", &house),
            ("a-yard", &yard),
            ("a-well", &well),
            ("b-yard", &yard),
            ("a-long-long-barn", &barn),
        ]);
        // There is room a line down, but over the barn's centre.
        assert_eq!(placed[3].at, P::new(0, 5700));
        assert_eq!(placed[4].line.unwrap()[0], P::new(0, 1700));
        assert_eq!(placer.overlapping, 0);
    }

    #[test]
    fn no_label_is_put_over_one_that_had_no_free_place() {
        let mut placer = placer();
        // A column of labels leaves no room for one nearly as wide as the map, which stays over
        // them. The label of the second yard would otherwise go a line down, onto the wide one.
        let column: Vec<Anchor> = (-6..=6)
            .map(|row| Anchor::Centre(P::new(0, row * 3000)))
            .collect();
        let mut labels: Vec<(&str, &Anchor)> = column.iter().map(|anchor| ("a", anchor)).collect();
        let wide = "a".repeat(100);
        let (house, yard) = (
            Anchor::Centre(P::new(0, 0)),
            Anchor::Centre(P::new(30_000, 2500)),
        );
        labels.extend([
            (wide.as_str(), &house),
            ("a-yard", &yard),
            ("b-yard", &yard),
        ]);
        let placed = placer.place(&labels);
        assert_eq!(placer.overlapping, 1);
        assert_eq!(placed[13].at, P::new(0, -600));
        assert_eq!(placed[14].at, P::new(30_000, 1900));
        assert_eq!(placed[15].at, P::new(30_000, 4200));
    }

    #[test]
    fn a_label_does_not_move_to_the_usual_place_of_another() {
        let mut placer = placer();
        let (house, yard) = (
            Anchor::Centre(P::new(0, 0)),
            Anchor::Centre(P::new(0, -2300)),
        );
        let placed = placer.place(&[("a-house", &house), ("b-house", &house), ("a-yard", &yard)]);
        assert_eq!(placed[1].at, P::new(0, 1700));
        assert_eq!(placed[2].at, P::new(0, -2900));
    }

    #[test]
    fn labels_with_no_free_place_stay_at_their_usual_place_and_are_counted() {
        let mut placer = placer();
        let house = Anchor::Centre(P::new(0, 0));
        let placed = placer.place(&[("a-house", &house); 200]);
        let usual = placed
            .iter()
            .filter(|label| label.at == P::new(0, -600))
            .count();
        // The first is there too, but overlaps none before it.
        assert_eq!(placer.overlapping, usual - 1);
        assert!((10..190).contains(&usual), "{usual}");
        for label in &placed {
            let (dx, dy) = (label.at.x.0, label.at.y.0 + 600);
            assert!(dx * dx + dy * dy <= 20_000 * 20_000, "{:?}", label.at);
        }
    }

    #[test]
    fn every_label_is_within_the_map() {
        let mut placer = placer();
        // The top-right corner of the map. Seven characters are 7.56 m wide, with 0.25 m of halo on
        // either side.
        let corner = Anchor::Centre(P::new(60_000, 20_000));
        let placed = placer.place(&[("a-tower", &corner), ("b-tower", &corner)]);
        assert_eq!(placed[0].at, P::new(55_970, 18_400));
        assert_eq!(placed[1].at, P::new(55_970, 16_100));
        assert_eq!(placer.overlapping, 0);
    }

    #[test]
    fn a_label_wider_than_the_map_is_within_the_sheet() {
        let mut placer = placer();
        let longest = "a".repeat(128);
        let edge = Anchor::Centre(P::new(60_000, 0));
        let placed = placer.place(&[(&longest, &edge)]);
        // It is 138.74 m wide with its halo, on a sheet 140 m wide.
        assert_eq!(placed[0].at, P::new(630, -600));
    }
}

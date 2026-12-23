//! The streets off the grid, and the strips of lots along them.

use tenure_core::document::Id;
use tenure_core::geom::{Point, centroid, rings_overlap};
use tenure_core::layers::cadastre::{CityBlock, CityBlockRecord};
use tenure_core::layers::position::{Position, Side, Span};
use tenure_core::layers::streets::{
    StreetNode, StreetNodeRecord, StreetSegment, StreetSegmentRecord,
};
use tenure_core::validate::plausibility::side_of_street;
use tenure_core::validate::topology::span_fault;

use super::super::{Course, Error, Spot, Strip, Way};
use super::{
    Builder, Ground, check_works, external, fault, id, key, lot_features, off_lot, parcel_id,
    segment_works, widths, wrong_depth,
};
use crate::line::{LONGEST_CURVE, Line, LineError, Step, trace};
use crate::strip::{self, Plot, Refusal, Size};

/// A segment of a street, placed.
struct Segment {
    id: Id,
    /// Where it starts and ends along its street.
    along: (u32, u32),
    width: u32,
    /// Its centreline.
    line: Vec<Point>,
}

/// A street, placed: its centreline, and the segments it is divided into.
struct PlacedWay<'a> {
    way: &'a Way,
    line: Line,
    segments: Vec<Segment>,
}

/// A stretch of a street segment that a lot fronts.
struct Fronted<'a> {
    segment: &'a Segment,
    span: Span<Id>,
}

impl PlacedWay<'_> {
    /// The frontage of `plot` on the side `side` of the street, with a span for each segment it
    /// fronts. A lot at a sharp bend can reach past the line of a segment, and then lies on the
    /// wrong side of it to front it.
    fn frontage(&self, side: Side, plot: &Plot) -> Vec<Fronted<'_>> {
        let Some(inside) = centroid(&plot.ring).map(|c| c.round()) else {
            return Vec::new();
        };
        let (a, b) = plot.along;
        self.segments
            .iter()
            .filter(|segment| segment.along.0 < b && a < segment.along.1)
            .map(|segment| {
                let (start, end) = segment.along;
                let span = Span {
                    along: segment.id.clone(),
                    side,
                    from: a.max(start) - start,
                    to: b.min(end) - start,
                };
                Fronted { segment, span }
            })
            .filter(|Fronted { segment, span }| {
                span_fault(&segment.line, segment.width, span, &plot.ring, inside).is_none()
            })
            .collect()
    }
}

/// Adds the streets that are not of the grid, and the strips along them.
pub(super) fn add(builder: &mut Builder<'_>) -> Result<(), Error> {
    let town = builder.town;
    let mut ways = Vec::with_capacity(town.ways.len());
    for way in &town.ways {
        ways.push(street(builder, way)?);
    }
    let mut placed: Vec<(&str, Vec<Point>)> = Vec::with_capacity(town.strips.len());
    for strip in &town.strips {
        let Some(way) = ways.iter().find(|placed| placed.way.id == strip.way) else {
            return Err(fault(format!(
                "the strip `{}` is on `{}`, which is not a street off the grid",
                strip.id, strip.way
            )));
        };
        let ring = lay_out(builder, way, strip)?;
        if let Some((other, _)) = placed.iter().find(|(_, r)| rings_overlap(r, &ring)) {
            return Err(fault(format!(
                "the strips `{other}` and `{}` overlap",
                strip.id
            )));
        }
        placed.push((&strip.id, ring));
    }
    Ok(())
}

/// Places the street `way`, and adds its nodes, its segments and its name.
fn street<'a>(builder: &mut Builder<'_>, way: &'a Way) -> Result<PlacedWay<'a>, Error> {
    let refuse = |what: String| Err(fault(format!("the street `{}` {what}", way.id)));
    if way.stretches.is_empty() {
        return refuse("has no stretches".into());
    }
    // The points the street passes, the steps between them, and the step at which each stretch
    // ends.
    let (mut points, mut steps, mut ends) = (vec![way.start], Vec::new(), Vec::new());
    for stretch in &way.stretches {
        if stretch.width == 0 {
            return refuse("has a stretch of no width".into());
        }
        let (through, step) = match &stretch.course {
            Course::Straight(to) => (std::slice::from_ref(to), Step::Straight),
            Course::Curve(through) => (through.as_slice(), Step::Curved),
        };
        if through.is_empty() {
            return refuse("has a curve through no points".into());
        }
        points.extend_from_slice(through);
        steps.resize(points.len() - 1, step);
        ends.push(steps.len());
    }
    let lines = match trace(&points, &steps) {
        Ok(lines) => lines,
        Err(LineError::NoLength(i)) => {
            return refuse(format!("passes the point {} twice running", i + 1));
        }
        Err(LineError::LongCurve(i)) => {
            return refuse(format!(
                "curves over more than {LONGEST_CURVE} dm after its point {}",
                i + 1
            ));
        }
        Err(LineError::TurnsBack(i)) => {
            return refuse(format!(
                "turns by more than a right angle where its curve after the point {} meets a \
                 straight stretch",
                i + 1
            ));
        }
        Err(LineError::BeyondLimit(_)) => {
            return refuse("lies beyond the coordinate limit".into());
        }
    };
    let Some(line) = Line::new(&lines.concat()) else {
        return refuse("is too long".into());
    };

    let mark = way.mark.unwrap_or(builder.town.mark);
    check_works(&way.id, &way.works, way.stretches.len())?;
    let rank = way.rank.as_deref().map(key).transpose()?;
    let node = |n: usize| id(&format!("{}-node-{}", way.id, n + 1));
    let bounds = std::iter::once(0).chain(ends.iter().copied());
    for (n, step) in bounds.clone().enumerate() {
        let record = StreetNodeRecord {
            gate: None,
            at: points[step],
        };
        builder.add::<StreetNode>(node(n)?, mark, None, record)?;
    }
    let mut segments: Vec<Segment> = Vec::with_capacity(way.stretches.len());
    let mut start = 0;
    for (n, (stretch, (first, last))) in way.stretches.iter().zip(bounds.zip(&ends)).enumerate() {
        let mut via = lines[first..*last].concat();
        via.dedup();
        let length = Line::new(&via).map_or(0, |line| line.length());
        let segment = id(&format!("{}-{}", way.id, n + 1))?;
        let record = StreetSegmentRecord {
            from: node(n)?,
            to: node(n + 1)?,
            kind: key(&stretch.kind)?,
            works: segment_works(segment.as_str(), &way.works, Some(n + 1))?,
            rank: rank.clone(),
            width: stretch.width,
            via: via[1..via.len() - 1].to_vec(),
        };
        builder.add::<StreetSegment>(segment.clone(), mark, None, record)?;
        segments.push(Segment {
            id: segment,
            along: (start, start + length),
            width: stretch.width,
            line: via,
        });
        start += length;
    }
    if let Some(name) = &way.name {
        let of = segments.iter().map(|segment| segment.id.clone()).collect();
        builder.name(id(&way.id)?, mark, name, of)?;
    }
    Ok(PlacedWay {
        way,
        line,
        segments,
    })
}

/// Adds the strip `strip` on the street `way`, with every lot in it, and gives its ring.
fn lay_out(
    builder: &mut Builder<'_>,
    way: &PlacedWay<'_>,
    strip: &Strip,
) -> Result<Vec<Point>, Error> {
    let of = format!("the strip `{}`", strip.id);
    let (from, to) = strip.along;
    if strip.side == Side::Centre {
        return Err(fault(format!("{of} is on neither side of its street")));
    }
    if from >= to || to > way.line.length() {
        return Err(fault(format!(
            "{of} is not in order along its street, which is {} dm long",
            way.line.length()
        )));
    }
    let mut fronted = way
        .segments
        .iter()
        .filter(|segment| segment.along.0 < to && from < segment.along.1)
        .map(|segment| segment.width);
    let width = fronted.next().unwrap_or_default();
    if fronted.any(|other| other != width) {
        return Err(fault(format!("{of} fronts stretches of different widths")));
    }
    let length = i32::try_from(to - from).map_err(|_| fault(format!("{of} is too long")))?;
    let sizes: Vec<Size> = strip
        .lots
        .iter()
        .zip(widths(&of, &strip.lots, length)?)
        .map(|(lot, width)| Size {
            width: width.unsigned_abs(),
            depth: lot.depth.unwrap_or(strip.depth),
        })
        .collect();
    let parcels = strip
        .lots
        .iter()
        .enumerate()
        .map(|(n, lot)| parcel_id(lot, &strip.id, n + 1))
        .collect::<Result<Vec<_>, _>>()?;
    let cut = strip::Strip::cut(&way.line, strip.side, width, from, &sizes).map_err(
        |Refusal { lot, fault: what }| fault(format!("the lot `{}` {what}", parcels[lot])),
    )?;

    let block = id(&strip.id)?;
    let mark = strip.mark.unwrap_or(builder.town.mark);
    let record = CityBlockRecord {
        generation: 0,
        ring: cut.ring.clone(),
    };
    let reference = external(strip.external.as_ref())?;
    builder.add::<CityBlock>(block.clone(), mark, reference, record)?;
    for ((lot, parcel), plot) in strip.lots.iter().zip(&parcels).zip(&cut.plots) {
        let frontage = way.frontage(strip.side, plot);
        if frontage.is_empty() {
            return Err(fault(format!(
                "the lot `{parcel}` is not beside the stretches of its street that it fronts"
            )));
        }
        let place = StripLot {
            block: &block,
            frontage,
            plot,
        };
        lot_features(builder, &place, parcel, lot, lot.mark.unwrap_or(mark))?;
    }
    Ok(cut.ring)
}

/// A lot of a strip.
struct StripLot<'a> {
    block: &'a Id,
    /// Its frontage, which has at least one span.
    frontage: Vec<Fronted<'a>>,
    plot: &'a Plot,
}

impl Ground for StripLot<'_> {
    fn block(&self) -> &Id {
        self.block
    }

    fn ring(&self) -> Vec<Point> {
        self.plot.ring.clone()
    }

    fn frontage(&self) -> Vec<Span<Id>> {
        let spans = self.frontage.iter();
        spans.map(|fronted| fronted.span.clone()).collect()
    }

    fn entrance(&self, structure: &Id, footprint: &[Point]) -> Result<Position<Id>, Error> {
        let (a, b) = self.plot.along;
        let middle = a + (b - a) / 2;
        // Where two segments meet in the middle, the entrance is on the second.
        self.frontage
            .iter()
            .rev()
            .filter(|Fronted { segment, span }| {
                let side = side_of_street(footprint, &segment.line);
                side == Side::Centre || side == span.side
            })
            .map(|Fronted { segment, span }| {
                let start = segment.along.0;
                let at = middle.clamp(start + span.from, start + span.to);
                let position = Position {
                    along: span.along.clone(),
                    side: span.side,
                    offset: at - start,
                };
                (middle.abs_diff(at), position)
            })
            .min_by_key(|&(away, _)| away)
            .map(|(_, position)| position)
            .ok_or_else(|| {
                fault(format!(
                    "the building `{structure}` is not beside the stretches of street that its \
                     lot fronts"
                ))
            })
    }

    fn footprint(&self, structure: &Id, depth: Option<u32>) -> Result<Vec<Point>, Error> {
        let depth = depth.unwrap_or(self.plot.depth);
        if !(1..=self.plot.depth).contains(&depth) {
            return Err(wrong_depth(structure, self.plot.depth));
        }
        self.plot
            .footprint(depth)
            .map_err(|what| fault(format!("the building `{structure}` {what}")))
    }

    fn point(&self, parcel: &Id, spot: Spot) -> Result<Point, Error> {
        let (a, b) = self.plot.along;
        self.plot
            .point(spot.along, spot.back)
            .ok_or_else(|| off_lot(parcel, spot, b - a, self.plot.rounded_depth()))
    }
}

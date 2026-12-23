//! Parcels, structures, frontages and dwellings: a city block's parcels tile it, each structure
//! stands within its parcel, each span of frontage lies along its parcel's edge on the parcel's
//! side of the street, and a structure's dwellings fit within its floors.

use super::{
    BLOCK_NOT_TILED, Context, DWELLINGS_EXCEED_STRUCTURE, FRONTAGE_OFF_PARCEL_EDGE,
    PARCEL_OUTSIDE_BLOCK, PARCELS_OVERLAP, POINT_WORK_OFF_PARCEL, STRUCTURE_OFF_PARCEL, count,
    error, measure, segment_line, subject_capitalised, usable_ring,
};
use crate::document::Id;
use crate::finding::Finding;
use crate::geom::{
    Location, Point, centroid, locate, ring_contains, rings_overlap, squared_distance_to_segment,
    twice_area,
};
use crate::layers::cadastre::{CityBlock, Parcel};
use crate::layers::dwellings::Dwelling;
use crate::layers::gazetteer::Named;
use crate::layers::position::{Side, Span};
use crate::layers::streets::StreetSegment;
use crate::layers::structures::Structure;
use crate::query::{line_length, piece_length, pieces, project};
use crate::table::Handle;
use crate::validate::Subject;
use crate::validate::features::{FeatureHandle, layer_of};

/// How far beyond half its street's width a span of frontage may lie from its parcel's edge, in
/// decimetres.
pub(in crate::validate) const FRONTAGE_REACH: u32 = 10;

/// Reports a parcel outside its city block or with frontage off its edge, a city block that its
/// parcels do not tile, and a structure off its parcel or with dwellings that do not fit it.
pub(super) fn check(context: &mut Context<'_>, handle: FeatureHandle, findings: &mut Vec<Finding>) {
    match handle {
        FeatureHandle::Beneath(Named::CityBlock(h)) => tiling(context, h, findings),
        FeatureHandle::Beneath(Named::Parcel(h)) => {
            outside_block(context, h, findings);
            frontage(context, h, findings);
            point_works(context, h, findings);
        }
        FeatureHandle::Beneath(Named::Structure(h)) => {
            off_parcel(context, h, findings);
            dwellings(context, h, findings);
        }
        _ => {}
    }
}

/// Reports point works outside their parcel's ring.
fn point_works(context: &mut Context<'_>, h: Handle<Parcel>, findings: &mut Vec<Finding>) {
    let parcels = &context.layers().physical.cadastre.parcels;
    let Some((_, row)) = context.get(parcels, h) else {
        return;
    };
    if row.points.is_empty() || !usable_ring(&row.ring) {
        return;
    }
    for (i, point) in row.points.iter().enumerate() {
        if point.at.is_within_limit() && locate(point.at, &row.ring) == Location::Outside {
            let message = format!(
                "{} has a point work outside its ring at index {i} in `points`. Move its `at` \
                 within the parcel.",
                subject_capitalised(context)
            );
            findings
                .push(error(context, POINT_WORK_OFF_PARCEL, [], message).with("index", count(i)));
        }
    }
}

/// Reports a parcel that does not lie within its city block.
fn outside_block(context: &mut Context<'_>, h: Handle<Parcel>, findings: &mut Vec<Finding>) {
    let cadastre = &context.layers().physical.cadastre;
    let Some((_, row)) = cadastre.parcels.get(h) else {
        return;
    };
    let Some((_, block)) = context.get(&cadastre.city_blocks, row.city_block) else {
        return;
    };
    if !usable_ring(&row.ring) || !usable_ring(&block.ring) || ring_contains(&block.ring, &row.ring)
    {
        return;
    }
    let id = cadastre
        .city_blocks
        .id(row.city_block)
        .expect("it was read");
    let message = format!(
        "{} does not lie within its city block `{id}`. Move its ring inside the city block's, or \
         name the city block it lies in.",
        subject_capitalised(context)
    );
    findings.push(error(context, PARCEL_OUTSIDE_BLOCK, [id.clone()], message));
}

/// Reports the parcels of a city block that overlap, and, where its parcels lie within it without
/// overlapping, the area of the city block they leave uncovered.
fn tiling(context: &mut Context<'_>, h: Handle<CityBlock>, findings: &mut Vec<Finding>) {
    let cadastre = &context.layers().physical.cadastre;
    let Some((_, block)) = cadastre.city_blocks.get(h) else {
        return;
    };
    let mut parcels: Vec<(Id, Vec<Point>)> = Vec::new();
    let mut whole = true;
    for referrer in context.referrers() {
        let Subject::Feature { layer, id } = referrer else {
            continue;
        };
        if layer != layer_of::<Parcel>() {
            continue;
        }
        let Some(parcel) = cadastre.parcels.handle(id.as_str()) else {
            continue;
        };
        let Some((_, row)) = context.get(&cadastre.parcels, parcel) else {
            continue;
        };
        if row.city_block != h {
            continue;
        }
        if usable_ring(&row.ring) {
            parcels.push((id, row.ring));
        } else {
            whole = false;
        }
    }
    // A city block with no parcels has not been divided yet.
    if (parcels.is_empty() && whole) || !usable_ring(&block.ring) {
        return;
    }
    let subject = subject_capitalised(context);
    for (i, (a, ring_a)) in parcels.iter().enumerate() {
        for (b, ring_b) in &parcels[i + 1..] {
            if rings_overlap(ring_a, ring_b) {
                whole = false;
                findings.push(error(
                    context,
                    PARCELS_OVERLAP,
                    [a.clone(), b.clone()],
                    format!(
                        "The parcels `{a}` and `{b}` of {} overlap, and a city block's parcels \
                         divide it without overlapping. Move their rings apart.",
                        super::subject(context)
                    ),
                ));
            }
        }
    }
    whole = whole
        && parcels
            .iter()
            .all(|(_, ring)| ring_contains(&block.ring, ring));
    if !whole {
        return;
    }
    let area = twice_area(&block.ring).unsigned_abs();
    let covered: u128 = parcels
        .iter()
        .map(|(_, ring)| twice_area(ring).unsigned_abs())
        .sum();
    if covered < area {
        // The areas are doubled, so the uncovered area is rounded up to whole square decimetres.
        let uncovered = (area - covered).div_ceil(2);
        findings.push(
            error(
                context,
                BLOCK_NOT_TILED,
                [],
                format!(
                    "{subject} is not covered by its parcels: {uncovered} dm² of it lies in none. \
                     Add a parcel there, or move the edges of its parcels or of the city block."
                ),
            )
            .with("uncovered", measure(uncovered)),
        );
    }
}

/// Reports a structure whose footprint does not lie within its parcel.
fn off_parcel(context: &mut Context<'_>, h: Handle<Structure>, findings: &mut Vec<Finding>) {
    let physical = &context.layers().physical;
    let Some((_, row)) = physical.structures.get(h) else {
        return;
    };
    let parcels = &physical.cadastre.parcels;
    let Some((_, parcel)) = context.get(parcels, row.parcel) else {
        return;
    };
    if !usable_ring(&row.footprint)
        || !usable_ring(&parcel.ring)
        || ring_contains(&parcel.ring, &row.footprint)
    {
        return;
    }
    let id = parcels.id(row.parcel).expect("it was read");
    let message = format!(
        "{} does not stand within its parcel `{id}`. Move its footprint inside the parcel's ring, \
         or name the parcel it stands on.",
        subject_capitalised(context)
    );
    findings.push(error(context, STRUCTURE_OFF_PARCEL, [id.clone()], message));
}

/// Reports each span of a parcel's frontage whose ends do not lie within half the street's width
/// and [`FRONTAGE_REACH`] of the parcel's ring, or that names the side of the street the parcel
/// does not lie on.
fn frontage(context: &mut Context<'_>, h: Handle<Parcel>, findings: &mut Vec<Finding>) {
    let Some((_, row)) = context.layers().physical.cadastre.parcels.get(h) else {
        return;
    };
    if !usable_ring(&row.ring) {
        return;
    }
    let inside = centroid(&row.ring).map(|c| c.round());
    for (i, span) in row.frontage.iter().enumerate() {
        let Some(fault) = described_fault(context, span, &row.ring, inside) else {
            continue;
        };
        let (segment, fault) = fault;
        let message = format!(
            "{} has a span of frontage, at index {i} of `frontage`, along the street segment \
             `{segment}`, {fault}. Give the span of the street the parcel faces.",
            subject_capitalised(context)
        );
        findings.push(
            error(context, FRONTAGE_OFF_PARCEL_EDGE, [segment], message).with("index", count(i)),
        );
    }
}

/// What is wrong with a span of frontage of the parcel with the ring `ring` and the rounded
/// centroid `inside`: the segment and the fault in words, or `None` if nothing is, or if the span
/// cannot be checked because its segment's line cannot be read or it has a finding of its own.
fn described_fault(
    context: &mut Context<'_>,
    span: &Span<Handle<StreetSegment>>,
    ring: &[Point],
    inside: Option<Point>,
) -> Option<(Id, String)> {
    let (segment, row, line) = segment_line(context, span.along)?;
    let length = line_length(&line);
    if span.from >= span.to || u64::from(span.to) > length {
        return None;
    }
    let fault = match span_fault(&line, row.width, span, ring, inside?)? {
        SpanFault::Far(end) => format!(
            "whose point at the offset {end} lies more than half the street's width and {} m from \
             the parcel's edge",
            FRONTAGE_REACH / 10
        ),
        SpanFault::OtherSide(side) => format!(
            "on its {} side, but the parcel lies on its {} side",
            side_name(span.side),
            side_name(side)
        ),
    };
    Some((segment, fault))
}

/// What is wrong with a span of frontage that lies within its street segment's line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanFault {
    /// The end at this offset lies too far from the parcel's edge.
    Far(u32),
    /// The parcel lies on this side of the street, and not the span's.
    OtherSide(Side),
}

/// What is wrong with the span `span` of the frontage of a parcel with the ring `ring` and the
/// rounded centroid `inside`, along a street segment with the line `line` and the width `width`, or
/// `None` if nothing is. The span lies within the line.
#[must_use]
pub fn span_fault<T>(
    line: &[Point],
    width: u32,
    span: &Span<T>,
    ring: &[Point],
    inside: Point,
) -> Option<SpanFault> {
    let reach = u128::from(width) + 2 * u128::from(FRONTAGE_REACH);
    for end in [span.from, span.to] {
        if !near_ring(point_at(line, u64::from(end))?, ring, reach) {
            return Some(SpanFault::Far(end));
        }
    }
    let side = project(line, inside)?.side;
    let other = span.side != Side::Centre && side != Side::Centre && side != span.side;
    other.then_some(SpanFault::OtherSide(side))
}

/// Whether `p` lies within half of `twice_reach` decimetres of an edge of `ring`.
pub(in crate::validate) fn near_ring(p: Point, ring: &[Point], twice_reach: u128) -> bool {
    ring.iter()
        .zip(ring.iter().cycle().skip(1))
        .any(|(&a, &b)| {
            let d = squared_distance_to_segment(p, a, b);
            4 * d.numerator() <= twice_reach * twice_reach * u128::from(d.denominator())
        })
}

/// A side of a street, in words.
pub(in crate::validate) fn side_name(side: Side) -> &'static str {
    match side {
        Side::Left => "left",
        Side::Right => "right",
        Side::Centre => "centre",
    }
}

/// The point at `offset` along `line`, measured as the queries measure, rounded to the nearest
/// decimetre on each axis with halves up. It lies on the first piece whose measured stretch holds
/// the offset, at the fraction of the piece's measured length that the offset is past its start.
/// It is `None` for an offset beyond the end of the line.
pub(in crate::validate) fn point_at(line: &[Point], offset: u64) -> Option<Point> {
    let mut start = 0;
    for (a, b) in pieces(line) {
        let length = piece_length(a, b);
        if offset <= start + length {
            if length == 0 {
                return Some(a);
            }
            let m = i128::from(length);
            let k = i128::from(offset - start);
            let at = |from: i32, to: i32| {
                let n = i128::from(from) * m + (i128::from(to) - i128::from(from)) * k;
                let r = (2 * n + m).div_euclid(2 * m);
                i32::try_from(r).expect("a point of a piece lies between its ends")
            };
            return Some(Point::new(at(a.x, b.x), at(a.y, b.y)));
        }
        start += length;
    }
    None
}

/// Reports a structure whose dwellings have more floor area than its footprint, in whole square
/// metres, times its storeys: one for each 200 cm of its height, held between the least and the
/// most storeys of its building type where the ruleset declares one, and otherwise at least one.
fn dwellings(context: &mut Context<'_>, h: Handle<Structure>, findings: &mut Vec<Finding>) {
    let layers = context.layers();
    let Some((_, row)) = layers.physical.structures.get(h) else {
        return;
    };
    let table = &layers.dwellings;
    let mut ids: Vec<Id> = Vec::new();
    let mut floor_area: u64 = 0;
    for referrer in context.referrers() {
        let Subject::Feature { layer, id } = referrer else {
            continue;
        };
        if layer != layer_of::<Dwelling>() {
            continue;
        }
        let Some(dwelling) = table.handle(id.as_str()) else {
            continue;
        };
        let Some((_, dwelling)) = context.get(table, dwelling) else {
            continue;
        };
        if dwelling.structure != h {
            continue;
        }
        floor_area += u64::from(dwelling.floor_area);
        ids.push(id);
    }
    if ids.is_empty() || !usable_ring(&row.footprint) {
        return;
    }
    // The area is doubled, in square decimetres: 200 of them make a square metre.
    let footprint = twice_area(&row.footprint).unsigned_abs() / 200;
    let by_height = row.height / 200;
    let building = context.ruleset().and_then(|ruleset| {
        let work = ruleset
            .mechanisms
            .settlements
            .works
            .get(row.kind.as_str())?;
        work.building()
            .map(|building| (work.id.clone(), building.storeys.clone()))
    });
    let (storeys, rule) = match &building {
        Some((kind, storeys)) => (
            by_height.clamp(storeys.least.get(), storeys.most.get()),
            format!(
                "one for each 200 cm of its height, at least {} and at most {} for its building type \
                 `{kind}`",
                storeys.least.get(),
                storeys.most.get()
            ),
        ),
        None => (
            by_height.max(1),
            "one for each 200 cm of its height".to_owned(),
        ),
    };
    let storeys = u128::from(storeys);
    let capacity = footprint * storeys;
    if u128::from(floor_area) <= capacity {
        return;
    }
    let storeys_text = if storeys == 1 {
        "1 storey".to_owned()
    } else {
        format!("{storeys} storeys")
    };
    let message = format!(
        "{} has dwellings of {floor_area} m² of floor in all, but holds {capacity} m²: \
         {footprint} m² of footprint on each of {storeys_text}, {rule}. Make its dwellings \
         smaller, or the structure larger.",
        subject_capitalised(context)
    );
    findings.push(
        error(context, DWELLINGS_EXCEED_STRUCTURE, ids, message)
            .with("floor_area", measure(floor_area))
            .with("capacity", measure(capacity)),
    );
}

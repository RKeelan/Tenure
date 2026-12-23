//! The checks that need no prior: a gate's node stands at its gate, city blocks and parcels keep
//! out of the carriageways, parcels of different city blocks and buildings do not overlap, a
//! frontage follows its parcel's edge, and an entrance is on its structure's side of the street
//! and near it.

use super::{
    BLOCK_ON_STREET, ENTRANCE_FAR_FROM_STRUCTURE, ENTRANCE_ON_WRONG_SIDE, FRONTAGE_GAP,
    GATE_NODE_OFF_GATE, PARCEL_ON_STREET, PARCELS_OVERLAP_ACROSS_BLOCKS, STRUCTURES_OVERLAP,
    metres, warning,
};
use crate::document::{FeatureTable, Id, Layer};
use crate::finding::Finding;
use crate::geom::{
    Location, Point, SegmentIntersection, SquaredDistance, centroid, locate, rings_overlap,
    segment_intersection, squared_distance, squared_distance_to_segment,
};
use crate::layers::Shape;
use crate::layers::cadastre::{CityBlock, ParcelRow};
use crate::layers::fortifications::FortificationShape;
use crate::layers::gazetteer::Named;
use crate::layers::position::Side;
use crate::layers::streets::StreetNode;
use crate::layers::structures::StructureRow;
use crate::query::{line_length, piece_length, pieces, project};
use crate::table::{Columns, Handle};
use crate::validate::features::{FeatureHandle, layer_of};
use crate::validate::topology::{
    FRONTAGE_REACH, count, error, measure, near_ring, point_at, segment_line, side_name, subject,
    subject_capitalised, usable_ring, within_limit,
};
use crate::validate::{Context, Subject};

/// How far beyond half its wall's width a street node may stand from its gate's point, in
/// decimetres.
const GATE_REACH: u32 = 10;

/// How far a city block or parcel may reach into the carriageway of a street, in decimetres. In a
/// street narrower than four times this it is a quarter of the street's width.
const CARRIAGEWAY_TOLERANCE: u32 = 10;

/// How far apart the points of a frontage that are compared with the parcel's edge lie, in
/// decimetres.
const FRONTAGE_STEP: usize = 10;

/// How far beyond half its street's width an entrance may be from its structure, in decimetres.
const ENTRANCE_REACH: u32 = 1000;

/// Reports what stands where it cannot, or is unlikely to.
pub(super) fn check(context: &mut Context<'_>, handle: FeatureHandle, findings: &mut Vec<Finding>) {
    match handle {
        FeatureHandle::Beneath(Named::StreetNode(h)) => findings.extend(gate_node(context, h)),
        FeatureHandle::Beneath(Named::CityBlock(h)) => block(context, h, findings),
        FeatureHandle::Beneath(Named::Parcel(h)) => {
            let parcels = &context.layers().physical.cadastre.parcels;
            if let Some((_, row)) = parcels.get(h)
                && usable_ring(&row.ring)
            {
                parcel_on_street(context, &row, findings);
                overlapping_parcels(context, &row, findings);
                frontage_gaps(context, &row, findings);
            }
        }
        FeatureHandle::Beneath(Named::Structure(h)) => {
            let structures = &context.layers().physical.structures;
            if let Some((_, row)) = structures.get(h)
                && usable_ring(&row.footprint)
            {
                entrances(context, &row, findings);
                overlapping_structures(context, &row, findings);
            }
        }
        _ => {}
    }
}

/// The features of `table` among the subject's neighbours, with their rows, in identifier order.
fn neighbours_of<L: Layer, C: Columns + Clone>(
    context: &mut Context<'_>,
    table: &FeatureTable<L, C>,
) -> Vec<(Id, C::Row)> {
    let mut found = Vec::new();
    for neighbour in context.neighbours() {
        if let Subject::Feature { layer, id } = neighbour
            && layer == layer_of::<L>()
            && let Some(handle) = table.handle(id.as_str())
            && let Some((_, row)) = context.get(table, handle)
        {
            found.push((id, row));
        }
    }
    found
}

/// The distance from `p` to the nearest edge of `ring`.
fn to_edge(p: Point, ring: &[Point]) -> Option<SquaredDistance> {
    ring.iter()
        .zip(ring.iter().cycle().skip(1))
        .map(|(&a, &b)| squared_distance_to_segment(p, a, b))
        .min()
}

/// Reports a street node that does not stand at its gate's point on the wall. A gate that is not
/// placed on a wall given as a line, or lies beyond its end, has a finding of topology.
fn gate_node(context: &mut Context<'_>, h: Handle<StreetNode>) -> Option<Finding> {
    let physical = &context.layers().physical;
    let fortifications = &physical.fortifications;
    let (_, (at, gate)) = physical.streets.nodes.get(h)?;
    let gate = gate?;
    let (_, row) = context.get(fortifications, gate)?;
    let FortificationShape::On(on) = row.shape else {
        return None;
    };
    let (_, wall) = context.get(fortifications, on.along)?;
    let FortificationShape::Shape(Shape::Line { line, width }) = wall.shape else {
        return None;
    };
    if !at.is_within_limit() || !within_limit(&line) {
        return None;
    }
    let point = point_at(&line, u64::from(on.offset))?;
    let squared = squared_distance(at, point);
    let twice_reach = u128::from(width) + 2 * u128::from(GATE_REACH);
    if 4 * u128::from(squared) <= twice_reach * twice_reach {
        return None;
    }
    let distance = squared.isqrt();
    let gate = fortifications.id(gate)?.clone();
    let message = format!(
        "{} stands {} from the point [{}, {}] of its gate `{gate}` on the wall. Move the node to \
         the gate, or the gate to where the street meets the wall.",
        subject_capitalised(context),
        metres(distance),
        point.x,
        point.y
    );
    Some(
        warning(context, GATE_NODE_OFF_GATE, [gate], message)
            .with("x", point.x)
            .with("y", point.y)
            .with("distance", measure(distance)),
    )
}

/// `line` with `by` decimetres taken from each end, or the point in its middle if nothing is
/// left.
fn trimmed(line: &[Point], by: u64) -> Vec<Point> {
    let length = line_length(line);
    if length <= 2 * by {
        return point_at(line, length / 2).into_iter().collect();
    }
    let mut out: Vec<Point> = point_at(line, by).into_iter().collect();
    let mut offset = 0;
    for (a, b) in pieces(line) {
        offset += piece_length(a, b);
        if by < offset && offset < length - by {
            out.push(b);
        }
    }
    out.extend(point_at(line, length - by));
    out
}

/// Whether the land within `ring` reaches further into the carriageway of a street `width` wide,
/// with the centreline `line`, than a metre, or a quarter of its width if that is less. The street
/// is its line less half its width at each end, so that a street that ends at another does not
/// reach across it. One no longer than its width is the disc about its middle that lies within its
/// ends.
#[must_use]
pub fn reaches_carriageway(ring: &[Point], line: &[Point], width: u32) -> bool {
    // Four times the reach from the centreline: half the width less the tolerance.
    let width = u128::from(width);
    let mut reach = (2 * width)
        .saturating_sub(4 * u128::from(CARRIAGEWAY_TOLERANCE))
        .max(width);
    if reach == 0 {
        return false;
    }
    let ends = [line.first(), line.last()];
    let line = trimmed(line, u64::try_from(width).unwrap_or(u64::MAX).div_ceil(2));
    if let [middle] = line[..] {
        for &end in ends.into_iter().flatten() {
            // The middle is rounded to a whole decimetre, so the disc stops one short of the end.
            let gap = squared_distance(middle, end).isqrt().saturating_sub(1);
            reach = reach.min(4 * u128::from(gap));
        }
    }
    if line.iter().any(|&p| locate(p, ring) == Location::Inside) {
        return true;
    }
    let near =
        |d: SquaredDistance| 16 * d.numerator() < reach * reach * u128::from(d.denominator());
    pieces(&line).into_iter().any(|(a, b)| {
        ring.iter()
            .zip(ring.iter().cycle().skip(1))
            .any(|(&c, &d)| {
                // A street that only touches the ring is within reach of it.
                segment_intersection(a, b, c, d) == SegmentIntersection::Crossing
                    || near(squared_distance_to_segment(a, c, d))
                    || near(squared_distance_to_segment(b, c, d))
                    || near(squared_distance_to_segment(c, a, b))
            })
    })
}

/// The street segments whose carriageways `ring`, the subject's, reaches into, with their lines
/// and widths.
fn streets_reached(context: &mut Context<'_>, ring: &[Point]) -> Vec<(Id, Vec<Point>, u32)> {
    let segments = &context.layers().physical.streets.segments;
    let mut reached = Vec::new();
    for (id, _) in neighbours_of(context, segments) {
        if let Some(handle) = segments.handle(id.as_str())
            && let Some((id, row, line)) = segment_line(context, handle)
            && reaches_carriageway(ring, &line, row.width)
        {
            reached.push((id, line, row.width));
        }
    }
    reached
}

/// The finding for a subject that reaches into the carriageway of `street`.
fn on_street(context: &Context<'_>, code: &'static str, street: Id) -> Finding {
    let message = format!(
        "{} reaches into the carriageway of the street segment `{street}`. Move its edge back to \
         the side of the street, or move or narrow the street.",
        subject_capitalised(context)
    );
    warning(context, code, [street], message)
}

/// Reports each street whose carriageway a city block reaches into.
fn block(context: &mut Context<'_>, h: Handle<CityBlock>, findings: &mut Vec<Finding>) {
    let Some((_, row)) = context.layers().physical.cadastre.city_blocks.get(h) else {
        return;
    };
    if !usable_ring(&row.ring) {
        return;
    }
    for (street, _, _) in streets_reached(context, &row.ring) {
        findings.push(on_street(context, BLOCK_ON_STREET, street));
    }
}

/// Reports each street whose carriageway a parcel reaches into and its city block does not.
fn parcel_on_street(context: &mut Context<'_>, row: &ParcelRow, findings: &mut Vec<Finding>) {
    let reached = streets_reached(context, &row.ring);
    if reached.is_empty() {
        return;
    }
    let blocks = &context.layers().physical.cadastre.city_blocks;
    let block = context
        .get(blocks, row.city_block)
        .map(|(_, block)| block.ring)
        .filter(|ring| usable_ring(ring));
    for (street, line, width) in reached {
        let reported = block
            .as_ref()
            .is_some_and(|ring| reaches_carriageway(ring, &line, width));
        if !reported {
            findings.push(on_street(context, PARCEL_ON_STREET, street));
        }
    }
}

/// Reports each parcel of another city block that the subject overlaps, where the subject is the
/// first of the two by identifier.
fn overlapping_parcels(context: &mut Context<'_>, row: &ParcelRow, findings: &mut Vec<Finding>) {
    let parcels = &context.layers().physical.cadastre.parcels;
    for (id, other) in neighbours_of(context, parcels) {
        if context.id() >= Some(&id)
            || other.city_block == row.city_block
            || !usable_ring(&other.ring)
            || !rings_overlap(&row.ring, &other.ring)
        {
            continue;
        }
        let message = format!(
            "{} overlaps the parcel `{id}` of another city block, and the same land lies in one \
             parcel only. Move their rings apart.",
            subject_capitalised(context)
        );
        findings.push(error(context, PARCELS_OVERLAP_ACROSS_BLOCKS, [id], message));
    }
}

/// The first point, of those a metre apart from the start, at which a span of frontage leaves the
/// edge of its parcel, as an offset along the street segment, though its ends lie along it. The
/// span runs between the offsets `from` and `to` of a segment with the line `line` and the width
/// `width`, and the parcel has the ring `ring`.
#[must_use]
pub fn frontage_gap(
    line: &[Point],
    width: u32,
    (from, to): (u32, u32),
    ring: &[Point],
) -> Option<u32> {
    if from >= to || u64::from(to) > line_length(line) {
        return None;
    }
    let twice_reach = u128::from(width) + 2 * u128::from(FRONTAGE_REACH);
    let near = |offset: u32| {
        point_at(line, u64::from(offset)).is_none_or(|p| near_ring(p, ring, twice_reach))
    };
    if !near(from) || !near(to) {
        return None;
    }
    (from..to)
        .step_by(FRONTAGE_STEP)
        .find(|&offset| !near(offset))
}

/// Reports each span of frontage whose ends lie along the parcel's edge while a point between
/// them does not. A span whose end does not has a finding of topology.
fn frontage_gaps(context: &mut Context<'_>, row: &ParcelRow, findings: &mut Vec<Finding>) {
    for (i, span) in row.frontage.iter().enumerate() {
        let Some((segment, street, line)) = segment_line(context, span.along) else {
            continue;
        };
        let Some(offset) = frontage_gap(&line, street.width, (span.from, span.to), &row.ring)
        else {
            continue;
        };
        let message = format!(
            "{} has a span of frontage, at index {i} of `frontage`, along the street segment \
             `{segment}`, whose point at the offset {offset} lies more than half the street's \
             width and {} from the parcel's edge, though its ends do not. Give a span for each \
             stretch of the street the parcel faces.",
            subject_capitalised(context),
            metres(u64::from(FRONTAGE_REACH))
        );
        findings.push(
            warning(context, FRONTAGE_GAP, [segment], message)
                .with("index", count(i))
                .with("offset", offset),
        );
    }
}

/// The side of the street segment with the line `line` that a structure with the footprint
/// `footprint` stands on, by its centroid. A structure past an end of the segment stands on neither
/// side of it, and is on its centre.
#[must_use]
pub fn side_of_street(footprint: &[Point], line: &[Point]) -> Side {
    centroid(footprint)
        .and_then(|centre| project(line, centre.round()))
        .filter(|nearest| 0 < nearest.offset && nearest.offset < line_length(line))
        .map_or(Side::Centre, |nearest| nearest.side)
}

/// Reports each entrance on the side of its street the structure does not stand on, and each far
/// from the structure. An entrance beyond the end of its street has a finding of topology.
fn entrances(context: &mut Context<'_>, row: &StructureRow, findings: &mut Vec<Finding>) {
    for (i, entrance) in row.entrances.iter().enumerate() {
        let Some((segment, street, line)) = segment_line(context, entrance.along) else {
            continue;
        };
        let Some(stop) = point_at(&line, u64::from(entrance.offset)) else {
            continue;
        };
        let side = side_of_street(&row.footprint, &line);
        if entrance.side != Side::Centre && side != Side::Centre && side != entrance.side {
            let message = format!(
                "{} has an entrance, at index {i} of `entrances`, on the {} side of the street \
                 segment `{segment}`, but stands on its {} side. Give the side the structure \
                 stands on.",
                subject_capitalised(context),
                side_name(entrance.side),
                side_name(side)
            );
            findings.push(
                warning(context, ENTRANCE_ON_WRONG_SIDE, [segment.clone()], message)
                    .with("index", count(i)),
            );
        }
        let twice_reach = u128::from(street.width) + 2 * u128::from(ENTRANCE_REACH);
        if locate(stop, &row.footprint) != Location::Outside
            || near_ring(stop, &row.footprint, twice_reach)
        {
            continue;
        }
        let distance = to_edge(stop, &row.footprint).map_or(0, |d| d.distance_floor());
        let message = format!(
            "{} has an entrance, at index {i} of `entrances`, on the street segment `{segment}`, \
             {} from its footprint. Give a position on the street nearer the structure.",
            subject_capitalised(context),
            metres(distance)
        );
        findings.push(
            warning(context, ENTRANCE_FAR_FROM_STRUCTURE, [segment], message)
                .with("index", count(i))
                .with("distance", measure(distance)),
        );
    }
}

/// Whether a structure is a building, rather than open ground, which a building may stand on or
/// around. Open ground has no height, or is of a kind the ruleset declares as ground.
fn is_building(context: &mut Context<'_>, row: &StructureRow) -> bool {
    let ground = context.ruleset().is_some_and(|ruleset| {
        ruleset
            .mechanisms
            .settlements
            .works
            .get(row.kind.as_str())
            .is_some_and(|work| work.stands_on_parcel() && work.building().is_none())
    });
    row.height > 0 && !ground
}

/// Reports each building that the subject, a building, overlaps, where the subject is the first of
/// the two by identifier.
fn overlapping_structures(
    context: &mut Context<'_>,
    row: &StructureRow,
    findings: &mut Vec<Finding>,
) {
    if !is_building(context, row) {
        return;
    }
    let structures = &context.layers().physical.structures;
    for (id, other) in neighbours_of(context, structures) {
        if context.id() >= Some(&id)
            || !usable_ring(&other.footprint)
            || !rings_overlap(&row.footprint, &other.footprint)
            || !is_building(context, &other)
        {
            continue;
        }
        let message = format!(
            "The footprints of {} and the structure `{id}` overlap. Move them apart, or make them \
             one structure.",
            subject(context)
        );
        findings.push(warning(context, STRUCTURES_OVERLAP, [id], message));
    }
}

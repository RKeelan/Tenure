//! Tier 1, geometry: whether every point lies within the coordinate limit, rings are valid, lines
//! have at least two vertices and some length, a breakline's vertices are distinct from their
//! neighbours, and districts lie within the districts they name.
//!
//! The coordinate limit is checked first. The predicates of [`crate::geom`] require every
//! coordinate to lie within it, so a feature with a point beyond it is not checked further, and
//! neither is anything whose check would read that point.

use super::Context;
use super::features::{FeatureHandle, Geometry, Shape as Subject};
use crate::document::Id;
use crate::finding::{Finding, Severity};
use crate::geom::{COORD_LIMIT, Point, RingError, check_ring, ring_contains};
use crate::layers::gazetteer::Named;

/// A point beyond the coordinate limit.
pub const COORDINATE_BEYOND_LIMIT: &str = "coordinate-beyond-limit";
/// A ring of fewer than three vertices.
pub const RING_TOO_FEW_VERTICES: &str = "ring-too-few-vertices";
/// A ring with two consecutive vertices at one point.
pub const RING_ZERO_LENGTH_EDGE: &str = "ring-zero-length-edge";
/// A ring whose edges meet other than at their shared vertices.
pub const RING_SELF_INTERSECTION: &str = "ring-self-intersection";
/// A ring whose vertices run clockwise.
pub const RING_CLOCKWISE: &str = "ring-clockwise";
/// A line of fewer than two vertices.
pub const LINE_TOO_FEW_VERTICES: &str = "line-too-few-vertices";
/// A line whose vertices are all at one point.
pub const LINE_ZERO_LENGTH: &str = "line-zero-length";
/// A breakline vertex at the same point as the vertex before it.
pub const LINE_REPEATED_VERTEX: &str = "line-repeated-vertex";
/// A district that does not lie within the district it names in `within`.
pub const DISTRICT_NOT_WITHIN: &str = "district-not-within";

/// Every geometric finding of the subject of `context`, in the order of the checks. Only
/// features of the physical layers have geometry.
pub(crate) fn check(context: &mut Context<'_>) -> Vec<Finding> {
    let within = within(context);
    let Some(subject) = context.shape() else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    if let Some(&p) = subject.own.iter().find(|p| !p.is_within_limit()) {
        findings.push(beyond_limit(subject, p));
    }
    if !findings.is_empty() || !within_limit(subject.geometry.points()) {
        return findings;
    }
    match &subject.geometry {
        Geometry::Ring {
            ring,
            either_winding,
        } => findings.extend(check_ring_of(subject, ring, *either_winding)),
        Geometry::Line {
            line,
            distinct_vertices,
            ..
        } => findings.extend(check_line(subject, line, *distinct_vertices)),
        Geometry::None | Geometry::Point(_) => {}
    }
    if let (Some((other, outer)), Geometry::Ring { ring, .. }) = (&within, &subject.geometry)
        && within_limit(outer)
        && is_simple(ring)
        && is_simple(outer)
        && !ring_contains(outer, ring)
    {
        findings.push(Finding::new(
            Severity::Error,
            DISTRICT_NOT_WITHIN,
            vec![subject.id.clone(), other.clone()],
            format!(
                "The ring of district `{}` does not lie within the ring of district `{other}`, \
                 which it names in `within`. Move its edge inside `{other}`'s, or change `within`.",
                subject.id
            ),
        ));
    }
    findings
}

/// For a district within another, the other and its ring, which the check reads.
fn within(context: &mut Context<'_>) -> Option<(Id, Vec<Point>)> {
    let Some(FeatureHandle::Beneath(Named::District(handle))) = context.handle() else {
        return None;
    };
    let districts = &context.layers().physical.districts;
    let (_, row) = districts.get(handle)?;
    let other = row.within?;
    let (_, other_row) = context.get(districts, other)?;
    Some((districts.id(other)?.clone(), other_row.ring))
}

/// Whether every point is within the coordinate limit.
fn within_limit(points: &[Point]) -> bool {
    points.iter().all(|p| p.is_within_limit())
}

/// Whether a ring is simple, in either winding, so that containment can be decided.
fn is_simple(ring: &[Point]) -> bool {
    matches!(check_ring(ring), Ok(()) | Err(RingError::Clockwise))
}

/// An error found in a subject, naming it.
fn error(subject: &Subject, code: &'static str, message: String) -> Finding {
    Finding::new(Severity::Error, code, vec![subject.id.clone()], message)
}

/// The finding for a point beyond the coordinate limit.
fn beyond_limit(subject: &Subject, p: Point) -> Finding {
    error(
        subject,
        COORDINATE_BEYOND_LIMIT,
        format!(
            "The {} `{}` has a point at [{}, {}], more than {COORD_LIMIT} dm from the origin on an \
             axis. Move it within the limit.",
            subject.kind, subject.id, p.x, p.y
        ),
    )
    .with("x", p.x)
    .with("y", p.y)
    .with("limit", COORD_LIMIT)
}

/// The finding for a ring that is not valid, if it is not.
fn check_ring_of(subject: &Subject, ring: &[Point], either_winding: bool) -> Option<Finding> {
    let what = format!("The {} of {} `{}`", subject.field, subject.kind, subject.id);
    let finding = match check_ring(ring) {
        Ok(()) => return None,
        Err(RingError::Clockwise) if either_winding => return None,
        Err(RingError::TooFewVertices) => error(
            subject,
            RING_TOO_FEW_VERTICES,
            format!(
                "{what} has {}. A ring needs at least 3; add vertices or remove the feature.",
                vertices(ring.len())
            ),
        )
        .with("vertices", count(ring.len())),
        Err(RingError::ZeroLengthEdge { edge }) => {
            let p = ring[edge];
            let next = (edge + 1) % ring.len();
            error(
                subject,
                RING_ZERO_LENGTH_EDGE,
                format!(
                    "{what} has vertices {edge} and {next} both at [{}, {}]. Remove one of them.",
                    p.x, p.y
                ),
            )
            .with("edge", count(edge))
            .with("x", p.x)
            .with("y", p.y)
        }
        Err(RingError::SelfIntersection { first, second }) => error(
            subject,
            RING_SELF_INTERSECTION,
            format!(
                "{what} crosses itself: edges {first} and {second} meet, where only consecutive \
                 edges may meet, at the vertex they share. Edge i runs from vertex i to the next. \
                 Move the vertices so that the edges do not meet."
            ),
        )
        .with("first", count(first))
        .with("second", count(second)),
        Err(RingError::Clockwise) => error(
            subject,
            RING_CLOCKWISE,
            format!(
                "{what} runs clockwise. Reverse the order of its vertices so that they run \
                 counter-clockwise."
            ),
        ),
    };
    Some(finding)
}

/// The finding for a line without two vertices, without length, or, where vertices must be
/// distinct, with a vertex repeating the one before it, if there is one.
fn check_line(subject: &Subject, line: &[Point], distinct_vertices: bool) -> Option<Finding> {
    let what = format!("The {} of {} `{}`", subject.field, subject.kind, subject.id);
    if line.len() < 2 {
        return Some(
            error(
                subject,
                LINE_TOO_FEW_VERTICES,
                format!(
                    "{what} has {}. A line needs at least 2; add a vertex or remove the \
                     feature.",
                    vertices(line.len())
                ),
            )
            .with("vertices", count(line.len())),
        );
    }
    let first = line[0];
    if line.iter().all(|&p| p == first) {
        return Some(
            error(
                subject,
                LINE_ZERO_LENGTH,
                format!(
                    "{what} has every vertex at [{}, {}], so it has no length and nothing can be \
                     placed along it. Move a vertex, or make the feature a point.",
                    first.x, first.y
                ),
            )
            .with("x", first.x)
            .with("y", first.y),
        );
    }
    if !distinct_vertices {
        return None;
    }
    let vertex = (1..line.len()).find(|&i| line[i] == line[i - 1])?;
    let p = line[vertex];
    Some(
        error(
            subject,
            LINE_REPEATED_VERTEX,
            format!(
                "{what} has vertex {vertex} at [{}, {}], the same point as vertex {}. Remove one \
                 of them; terrain with a repeated vertex cannot be baked.",
                p.x,
                p.y,
                vertex - 1
            ),
        )
        .with("vertex", count(vertex))
        .with("x", p.x)
        .with("y", p.y),
    )
}

/// A number of vertices, in words.
fn vertices(n: usize) -> String {
    match n {
        0 => "no vertices".to_owned(),
        1 => "1 vertex".to_owned(),
        n => format!("{n} vertices"),
    }
}

/// A count or an index as a number of a finding.
fn count(n: usize) -> i64 {
    i64::try_from(n).expect("a count fits in an i64")
}

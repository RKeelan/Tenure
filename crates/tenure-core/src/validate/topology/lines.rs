//! Positions and spans along lines, and gates: a position lies within the line it lies along, a
//! fortification placed `on` another lies along a wall given as a line, a span ends after it
//! starts and within its line, and a street node's gate is placed on a wall.

use super::{
    Context, GATE_NOT_PLACED_ON_WALL, POSITION_BEYOND_END, POSITION_NOT_ON_LINE, SPAN_BEYOND_END,
    SPAN_EMPTY, count, error, segment_line, subject_capitalised, within_limit,
};
use crate::finding::Finding;
use crate::layers::Shape;
use crate::layers::fortifications::FortificationShape;
use crate::layers::gazetteer::Named;
use crate::query::line_length;
use crate::validate::features::FeatureHandle;

/// Reports the subject's positions and spans that do not lie within their lines, a fortification
/// placed on one not given as a line, and a street node whose gate is not placed on a wall.
pub(super) fn check(context: &mut Context<'_>, handle: FeatureHandle, findings: &mut Vec<Finding>) {
    let FeatureHandle::Beneath(named) = handle else {
        return;
    };
    let physical = &context.layers().physical;
    match named {
        Named::Fortification(h) => {
            if let Some((_, row)) = physical.fortifications.get(h)
                && let FortificationShape::On(on) = row.shape
            {
                placed_on(context, on.along, on.offset, findings);
            }
        }
        Named::StreetNode(h) => {
            if let Some((_, (_, Some(gate)))) = physical.streets.nodes.get(h) {
                let fortifications = &physical.fortifications;
                if let Some((_, row)) = context.get(fortifications, gate)
                    && !matches!(row.shape, FortificationShape::On(_))
                {
                    let id = fortifications.id(gate).expect("it was read").clone();
                    let message = format!(
                        "{} has the gate `{id}`, which is not placed `on` a wall, and a street \
                         passes through a gate in a wall. Place the gate on the wall, or remove \
                         the node's `gate`.",
                        subject_capitalised(context)
                    );
                    findings.push(error(context, GATE_NOT_PLACED_ON_WALL, [id], message));
                }
            }
        }
        Named::Structure(h) => {
            let Some((_, row)) = physical.structures.get(h) else {
                return;
            };
            for (i, entrance) in row.entrances.iter().enumerate() {
                let Some((segment, _, line)) = segment_line(context, entrance.along) else {
                    continue;
                };
                let length = line_length(&line);
                if u64::from(entrance.offset) > length {
                    let message = format!(
                        "{} has an entrance, at index {i} of `entrances`, at the offset {} along \
                         the street segment `{segment}`, which is {length} dm long. Give an \
                         offset within the segment.",
                        subject_capitalised(context),
                        entrance.offset
                    );
                    findings.push(
                        error(context, POSITION_BEYOND_END, [segment], message)
                            .with("index", count(i))
                            .with("offset", entrance.offset)
                            .with("length", super::measure(length)),
                    );
                }
            }
        }
        Named::Parcel(h) => {
            let Some((_, row)) = physical.cadastre.parcels.get(h) else {
                return;
            };
            for (i, span) in row.frontage.iter().enumerate() {
                let subject = subject_capitalised(context);
                if span.from >= span.to {
                    let segments = &physical.streets.segments;
                    let segment = segments.id(span.along).cloned();
                    let message = format!(
                        "{subject} has a span of frontage, at index {i} of `frontage`, from {} to \
                         {}, which does not end after it starts. Give a `to` greater than its \
                         `from`.",
                        span.from, span.to
                    );
                    findings.push(
                        error(context, SPAN_EMPTY, segment, message)
                            .with("index", count(i))
                            .with("from", span.from)
                            .with("to", span.to),
                    );
                }
                let Some((segment, _, line)) = segment_line(context, span.along) else {
                    continue;
                };
                let length = line_length(&line);
                if u64::from(span.from.max(span.to)) > length {
                    let message = format!(
                        "{subject} has a span of frontage, at index {i} of `frontage`, from {} to \
                         {} along the street segment `{segment}`, which is {length} dm long. Keep \
                         the span within the segment.",
                        span.from, span.to
                    );
                    findings.push(
                        error(context, SPAN_BEYOND_END, [segment], message)
                            .with("index", count(i))
                            .with("from", span.from)
                            .with("to", span.to)
                            .with("length", super::measure(length)),
                    );
                }
            }
        }
        _ => {}
    }
}

/// Reports a fortification placed `on` the fortification `along` at `offset`, if `along` is not
/// given as a line or the offset lies beyond its end.
fn placed_on(
    context: &mut Context<'_>,
    along: crate::table::Handle<crate::layers::fortifications::Fortification>,
    offset: u32,
    findings: &mut Vec<Finding>,
) {
    let fortifications = &context.layers().physical.fortifications;
    let Some((_, row)) = context.get(fortifications, along) else {
        return;
    };
    let id = fortifications.id(along).expect("it was read").clone();
    let subject = subject_capitalised(context);
    match row.shape {
        FortificationShape::Shape(Shape::Line { line, .. }) => {
            if !within_limit(&line) {
                return;
            }
            let length = line_length(&line);
            if u64::from(offset) > length {
                let message = format!(
                    "{subject} is placed `on` the fortification `{id}` at the offset {offset}, \
                     but `{id}` is {length} dm long. Give an offset within it."
                );
                findings.push(
                    error(context, POSITION_BEYOND_END, [id], message)
                        .with("offset", offset)
                        .with("length", super::measure(length)),
                );
            }
        }
        _ => {
            let message = format!(
                "{subject} is placed `on` the fortification `{id}`, which is not given as a line, \
                 and a position is measured along a line. Place it on a wall given as a line, or \
                 give it a shape of its own."
            );
            findings.push(error(context, POSITION_NOT_ON_LINE, [id], message));
        }
    }
}

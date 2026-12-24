//! The part of the place that commands change, in the digest of a run.

use tenure_core::document::{Frame, Id, Status};
use tenure_core::geom::Point;
use tenure_core::layers::PhysicalLayers;
use tenure_core::random::text_key;

use crate::digest::{Digest, list_word};

/// Adds the street graph to `digest`. A feature's row is the [`text_key`] of its identifier, and a
/// text or a reference is written as the key of the text or of the identifier. The works of a
/// segment are a set, so each is a value of its own, and their order does not count.
pub(crate) fn add_streets_to_digest(physical: &PhysicalLayers, digest: &mut Digest) {
    let nodes = &physical.streets.nodes;
    for (id, node) in nodes.index().iter() {
        let row = text_key(id.as_str());
        let (frame, (at, gate)) = nodes.get(node).expect("the index holds only live rows");
        digest.add("street-nodes.status", row, status_word(&frame));
        digest.add("street-nodes.external", row, external_word(&frame));
        let gate = gate.map(|gate| physical.fortifications.id(gate));
        digest.add("street-nodes.gate", row, gate.map_or(0, reference_word));
        digest.add("street-nodes.at", row, point_word(at));
    }
    let segments = &physical.streets.segments;
    for (id, segment) in segments.index().iter() {
        let row = text_key(id.as_str());
        let (frame, segment) = segments
            .get(segment)
            .expect("the index holds only live rows");
        let mut add = |column, word| digest.add(column, row, word);
        add("street-segments.status", status_word(&frame));
        add("street-segments.external", external_word(&frame));
        add(
            "street-segments.from",
            reference_word(nodes.id(segment.from)),
        );
        add("street-segments.to", reference_word(nodes.id(segment.to)));
        add("street-segments.kind", text_key(segment.kind.as_str()));
        for work in &segment.works {
            add("street-segments.works", text_key(work.as_str()));
        }
        let rank = segment.rank.map_or(0, |rank| text_key(rank.as_str()));
        add("street-segments.rank", rank);
        add("street-segments.width", segment.width.into());
        let via = segment.via.into_iter().map(point_word);
        add("street-segments.via", list_word(via));
    }
}

/// A feature's status, which is never zero, so that every feature adds to the digest.
fn status_word(frame: &Frame) -> u64 {
    match frame.status {
        Status::Canon => 1,
        Status::Placeholder => 2,
        Status::Generated => 3,
    }
}

/// A feature's external reference, or zero for none.
fn external_word(frame: &Frame) -> u64 {
    frame.external.as_deref().map_or(0, text_key)
}

/// The feature a reference is to, or one if it is no longer in the place.
fn reference_word(id: Option<&Id>) -> u64 {
    id.map_or(1, |id| text_key(id.as_str()))
}

/// A point, with x in the high 32 bits and y in the low.
fn point_word(point: Point) -> u64 {
    (u64::from(point.x.cast_unsigned()) << 32) | u64::from(point.y.cast_unsigned())
}

//! Road surfaces, bridges and the discs that close the gaps at junctions.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, greatest, left, shift};
use tenure_buildings::numbers::{cos, sin};
use tenure_town::town::Work;

use super::{cover, object};
use crate::effort::Effort;
use crate::frontage::Lines;
use crate::land::written;
use crate::layers::Layers;

struct Joint {
    id: String,
    point: Point,
    radius: f64,
    paved: bool,
    count: usize,
}

fn surface(paved: bool) -> (&'static str, f64) {
    if paved {
        ("paving", 0.02)
    } else {
        ("earth", 0.01)
    }
}

pub(super) fn lay(
    layers: &Layers,
    lines: &Lines,
    works: &mut Vec<Work>,
    effort: &mut Effort,
) -> Result<(), Failure> {
    let mut places: BTreeMap<String, usize> = BTreeMap::new();
    let mut joints: Vec<Joint> = Vec::new();
    for road in &layers.street_segments {
        if road.surveyed {
            continue;
        }
        let width = road.width / 10.0;
        let h = width / 2.0;
        let bridge = road.works.iter().any(|w| w == "bridge");
        let paved = road.works.iter().any(|w| w == "paving");
        for (i, piece) in lines.pieces(&road.id)?.iter().enumerate() {
            let id = if i == 0 {
                road.id.clone()
            } else {
                format!("{}-{i}", road.id)
            };
            let (a, b, axis) = (piece.a, piece.b, piece.axis);
            if bridge {
                effort.add(1)?;
                let mut span = object(id, "bridge", shift(a, axis, piece.size / 2.0), 0.02, axis);
                span.length = piece.size;
                span.width = width;
                works.push(Work::Object(span));
                continue;
            }
            let normal = left(axis);
            for point in [a, b] {
                let [x, y] = point.map(written);
                let key = format!("{x},{y}");
                if let Some(&place) = places.get(&key) {
                    let joint = &mut joints[place];
                    joint.radius = greatest(joint.radius, h);
                    joint.paved |= paved;
                    joint.count += 1;
                } else {
                    effort.hold(256, 1)?;
                    places.insert(key.clone(), joints.len());
                    joints.push(Joint {
                        id: key,
                        point,
                        radius: h,
                        paved,
                        count: 1,
                    });
                }
            }
            let ring = vec![
                shift(a, normal, -h),
                shift(b, normal, -h),
                shift(b, normal, h),
                shift(a, normal, h),
            ];
            let (kind, height) = surface(paved);
            cover(works, id, kind, ring, height, effort)?;
        }
    }
    // The first piece that reaches each joint decides the order of the junctions.
    let circle: [Point; 16] = std::array::from_fn(|i| {
        let angle = i as f64 * PI / 8.0;
        [cos(angle), sin(angle)]
    });
    for joint in joints {
        if joint.count >= 2 {
            let ring = circle
                .map(|axis| shift(joint.point, axis, joint.radius))
                .to_vec();
            let (kind, height) = surface(joint.paved);
            cover(
                works,
                format!("junction-{}", joint.id),
                kind,
                ring,
                height,
                effort,
            )?;
        }
    }
    effort.release(256, places.len() as u64);
    Ok(())
}

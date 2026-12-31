//! Draws the parts of a building, the sides of the openings that they are set back in, and the
//! flashings of those that go through a roof.

use crate::catalogue::{Arch, Backing, Drawing, Part, Reduction, Vector};
use crate::drawing::{Builder, Detail, Pose, Recess, Vertex, region, vertex};
use crate::failure::Failure;
use crate::geometry::{Point, at, greatest, right, shift};
use crate::names::Names;
use crate::openings::Opening;
use crate::parts::{Attachment, Role};
use crate::shell::arch;

/// The surface of a drawing, which for a mesh is that of its first material
fn first_surface(drawing: &Drawing) -> Result<&String, Failure> {
    match drawing {
        Drawing::Sprite(sprite) => Ok(&sprite.surface),
        Drawing::Mesh(mesh) => mesh.bindings.values().next().ok_or_else(Failure::empty),
    }
}

pub fn draw_parts<'a>(
    b: &mut Builder<'a>,
    known: &'a Names<Part>,
    parts: &[Attachment<'a>],
    openings: &[Opening<'a>],
    detail: Detail,
) -> Result<(), Failure> {
    for attached in parts {
        draw_part(b, known, attached, openings, detail)?;
    }
    Ok(())
}

fn draw_part<'a>(
    b: &mut Builder<'a>,
    known: &'a Names<Part>,
    attached: &Attachment<'a>,
    openings: &[Opening<'a>],
    detail: Detail,
) -> Result<(), Failure> {
    let place = attached.location.place();
    let key = b.key(attached.role.name(), place);
    let part = known.get(attached.id);
    let part = part.ok_or_else(|| Failure::Faulty("Missing planned part".to_owned()))?;
    let is_flat = b.has(Reduction::FlatParts) && matches!(part.middle, Drawing::Sprite(_));
    let drawing = match detail {
        Detail::Near if !is_flat => &part.near,
        _ => &part.middle,
    };
    let opening = attached.opening.map(|i| &openings[i]);
    let reveal = opening
        .filter(|_| attached.role != Role::Surround)
        .and_then(|o| Some((o, o.row.reveal?)));
    // The shader draws the sides of the opening, or else they are faces.
    let recess = reveal
        .filter(|_| b.has(Reduction::Reveals))
        .map(|(o, reveal)| {
            let across = if reveal.panes { -1.0 } else { 1.0 };
            let up = match reveal.backing {
                Backing::Face => -1.0,
                Backing::Separate => 1.0,
            };
            Recess {
                depth: [
                    across * reveal.depth / o.width,
                    up * reveal.depth / (o.head - o.sill),
                ],
                lining: reveal.lining,
            }
        });
    let reveal = reveal.map(|(_, reveal)| reveal);
    let reveal = reveal.filter(|r| recess.is_none() && r.depth != 0.0 && !r.depth.is_nan());
    let depth = reveal.map_or(0.0, |reveal| reveal.depth);

    let [x, y, z] = attached.position;
    if let Some(flashing) = &attached.flashing {
        let surface = first_surface(drawing)?;
        let key = b.key("flashing", place);
        let top = flashing.iter().map(|p| p[2]).fold(z, greatest) + 0.04;
        for (i, &p) in flashing.iter().enumerate() {
            let q = *at(flashing, i + 1);
            let raised = |[x, y, _]: Vector| [x, y, top];
            let corners = [p, q, raised(q), raised(p)];
            let corners = corners.map(|[x, y, z]| vertex([x, y], z));
            b.face(&key, surface, &corners)?;
        }
    }
    let out = right(attached.axis);
    let point = |[u, v]: Point, d: f64| {
        let along = shift([x, y], attached.axis, u);
        vertex(shift(along, out, d), z + v)
    };
    let facets = b.has(Reduction::Facets);
    // The opening's edge, from its middle at the sill
    let outline = |o: &Opening| -> Vec<Point> {
        let sill = [[-o.width / 2.0, 0.0], [o.width / 2.0, 0.0]];
        let head = arch(o, facets).into_iter().rev();
        let head = head.map(|[x, h]| [x - o.centre, h - o.sill]);
        sill.into_iter().chain(head).collect()
    };
    if let (Some(o), Some(reveal)) = (opening, reveal) {
        let surface = first_surface(drawing)?;
        let side = |p: Point, d: f64| Vertex {
            tint: Some(reveal.lining),
            ..point(p, d)
        };
        let outline = outline(o);
        for (i, &p) in outline.iter().enumerate() {
            let q = *at(&outline, i + 1);
            let corners = [side(p, 0.0), side(q, 0.0), side(q, -depth), side(p, -depth)];
            b.face(&key, surface, &corners)?;
        }
    }
    let sprite = match drawing {
        Drawing::Sprite(sprite) => sprite,
        Drawing::Mesh(mesh) => {
            let position = match reveal {
                Some(_) => [x - out[0] * depth, y - out[1] * depth, z],
                None => attached.position,
            };
            let pose = Pose {
                position,
                axis: attached.axis,
                scale: attached.scale,
            };
            let size = opening.map(|o| [o.width, o.head - o.sill]);
            b.instance(key, pose, size, mesh, recess);
            return Ok(());
        }
    };
    let patch = region(b.surfaces, b.surface(&sprite.surface), &sprite.region)?;
    let [width, height] = [0, 1].map(|i| sprite.size[i] * attached.scale[i]);
    let [left, bottom] = [0, 1].map(|i| -sprite.pivot[i] * attached.scale[i]);
    let points = match opening {
        Some(o) if o.row.shape != Arch::Flat => outline(o),
        _ => vec![
            [left, bottom],
            [left + width, bottom],
            [left + width, bottom + height],
            [left, bottom + height],
        ],
    };
    let corner = |p: Point| {
        let across = [(p[0] - left) / width, (p[1] - bottom) / height];
        let uv = [0, 1].map(|i| patch.origin[i] + across[i] * patch.size[i]);
        Vertex {
            uv: Some(uv),
            recess: recess.map(|recess| (across, recess)),
            ..point(p, -depth)
        }
    };
    let corners: Vec<Vertex> = points.into_iter().map(corner).collect();
    b.face(&key, &sprite.surface, &corners)
}

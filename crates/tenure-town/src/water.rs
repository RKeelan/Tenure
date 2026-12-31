//! The faces of rivers and ponds.

use tenure_buildings::catalogue::Vector;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, area, clamp, clip, dot, greatest, hypot, least, length, shift, sub, triangles, unit,
};

use crate::canvas::{Canvas, Corner, ripple};
use crate::ground::{Channel, GRADE, OpenBank, channel, open, open_banks, yielding};
use crate::{check_outline, faulty};

/// Draws the banks of one of a town's rivers in `ground`, and its water in `water`. The water is in
/// strips along the river, about 3 m wide, whose images are mirrored to meet.
pub fn river(
    canvas: &mut Canvas,
    water: usize,
    ground: usize,
    channels: &[Channel],
    index: usize,
) -> Result<(), Failure> {
    let channel = channel(channels, index)?;
    let level = channel.level;
    let fall = GRADE - level;
    for OpenBank { bank, pieces } in open_banks(channels, index)? {
        let n = hypot([fall, bank.run]);
        let normal = [
            (-bank.side * bank.normal[0] * fall) / n,
            bank.run / n,
            (bank.side * bank.normal[1] * fall) / n,
        ];
        for piece in pieces {
            let corners = piece.iter().map(|&p| {
                let k = bank.fall(p);
                Corner {
                    position: [p[0], bank.height(p), -p[1]],
                    normal,
                    uv: p.map(|n| n / 48.0),
                    colour: [1.0 - 0.61 * k, 1.0 - 0.7 * k, 1.0 - 0.78 * k],
                }
            });
            canvas.face(ground, corners)?;
        }
    }
    let [a, b, d] = channel.corners()?;
    let across = sub(d, a);
    let (width, normal) = (length(across), unit(across));
    let sheets = yielding(channels, index)?;
    let strips = (width / 3.0).ceil();
    // None if it is NaN, and the greatest `usize` if it is past that
    let count = strips as usize;
    // Each strip is cut by every sheet.
    canvas.count_strips(count.saturating_mul(1 + sheets.len()))?;
    for i in 0..count {
        let [from, to] = [i, i + 1].map(|i| i as f64 / strips);
        let near = shift(a, across, from);
        let mut pieces = vec![vec![
            near,
            shift(b, across, from),
            shift(b, across, to),
            shift(a, across, to),
        ]];
        for sheet in &sheets {
            pieces = open(pieces, sheet)?;
        }
        for piece in pieces {
            let corners = piece.iter().map(|&p| {
                let k = (dot(sub(p, near), normal) * strips) / width;
                ripple(p, level, if i % 2 == 1 { 1.0 - k } else { k })
            });
            canvas.face(water, corners)?;
        }
    }
    Ok(())
}

/// Fills any outline with flat water, in strips 3 m wide from south to north.
pub fn pool(canvas: &mut Canvas, water: usize, ring: &[Point], level: f64) -> Result<(), Failure> {
    check_outline(ring)?;
    for corners in triangles(ring) {
        let mut triangle = corners.map(|i| ring[i]);
        if area(&triangle) < 0.0 {
            triangle.reverse();
        }
        let [p, q, r] = triangle.map(|[_, north]| north);
        let (south, north) = (least(least(p, q), r), greatest(greatest(p, q), r));
        let mut i = (south / 3.0).floor();
        canvas.count_strips((north / 3.0 - i).ceil() as usize)?;
        while 3.0 * i < north {
            if i + 1.0 == i {
                // The strips are so far away that numbers can't tell one from the next.
                return Err(faulty("Too many strips of water"));
            }
            let strip = clip(&clip(&triangle, |p| p[1] - 3.0 * i), |p| {
                3.0 * (i + 1.0) - p[1]
            });
            let corners = strip.iter().map(|&p| {
                let k = clamp(p[1] / 3.0 - i, 0.0, 1.0);
                ripple(p, level, if i % 2.0 == 0.0 { k } else { 1.0 - k })
            });
            canvas.face(water, corners)?;
            i += 1.0;
        }
    }
    Ok(())
}

/// Draws the strip between two lines, as two triangles for each stretch, so that the faces of
/// banks, ramps and retaining walls have their own normals. `repeat` is the size of one repeat of
/// the surface's images, and is for ground alone.
pub fn terrain(
    canvas: &mut Canvas,
    place: usize,
    [a, b]: [&[Vector]; 2],
    water: bool,
    repeat: [f64; 2],
) -> Result<(), Failure> {
    if a.len() != b.len() {
        return Err(faulty("Mismatched terrain profiles"));
    }
    for i in 1..a.len() {
        let [near, far] = [i - 1, i].map(|i| i % 2 == 1);
        let (p, q) = ((a[i - 1], near), (b[i - 1], near));
        let (r, s) = ((a[i], far), (b[i], far));
        for triangle in [[p, q, r], [r, q, s]] {
            let normal = normal(triangle.map(|([x, y, z], _)| [x, z, -y]));
            let corners = triangle.into_iter().map(|([x, y, z], odd)| {
                let position = [x, z, -y];
                if water {
                    return Corner {
                        position,
                        normal,
                        uv: [x / 4.0 + y / 12.0, if odd { 0.59 } else { 0.12 }],
                        colour: [0.75, 0.92, 1.0],
                    };
                }
                // The images run up a face that looks east or west.
                let along = x + if normal[0].abs() > 0.7 { y } else { 0.0 };
                Corner {
                    position,
                    normal,
                    uv: [along / repeat[0], (y + z) / repeat[1]],
                    colour: [greatest(0.35, normal[1]); 3],
                }
            });
            canvas.face(place, corners)?;
        }
    }
    Ok(())
}

/// The direction that a triangle faces, as three.js works it out. It is 0 if there is none.
fn normal([v, w, u]: [Vector; 3]) -> Vector {
    let from = |p: Vector| [p[0] - v[0], p[1] - v[1], p[2] - v[2]];
    let ([ax, ay, az], [bx, by, bz]) = (from(w), from(u));
    let [x, y, z] = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx];
    let length = (x * x + y * y + z * z).sqrt();
    // A length of 0 or NaN counts as 1.
    let share = 1.0 / if length > 0.0 { length } else { 1.0 };
    [x * share, y * share, z * share]
}

#[cfg(test)]
mod tests {
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    use super::*;
    use crate::MOST_STRIPS;

    #[test]
    fn a_strip_of_water_in_too_many_pieces_is_refused() {
        // Narrow rivers that lie across and along one strip in the middle of a wide one
        let ring = |x: f64, y: f64, along: f64, across: f64| {
            [
                [x, y],
                [x + along, y],
                [x + along, y + across],
                [x, y + across],
            ]
        };
        let grid = |count: usize| {
            let i = |i| i as f64 / count as f64;
            let across = (0..count).map(|n| ring(100.0 * i(n), 17.0, 0.1, 5.0));
            let along = (0..count).map(|n| ring(-1.0, 18.1 + 2.5 * i(n), 102.0, 0.01));
            let mut rings: Vec<_> = across.chain(along).collect();
            rings.push(ring(0.0, 0.0, 100.0, 39.0));
            rings
        };
        let draw = |count| {
            let rings = grid(count);
            let channels: Vec<_> = rings
                .iter()
                .map(|ring| Channel { ring, level: -2.0 })
                .collect();
            let mut canvas = Canvas::default();
            let place = canvas.buffer("water");
            river(&mut canvas, place, place, &channels, channels.len() - 1)
        };
        assert_eq!(draw(30), Ok(()));
        assert_eq!(draw(120), Err(faulty("Too many pieces of a river")));
    }
    #[test]
    fn a_strip_counts_again_for_each_river_it_gives_way_to() {
        // Three level rivers that are apart, each in two strips. The first gives way to none, and
        // the last to two.
        let rings = [0.0, 10.0, 20.0].map(|y| [[0.0, y], [9.0, y], [9.0, y + 6.0], [0.0, y + 6.0]]);
        let channels: Vec<_> = rings
            .iter()
            .map(|ring| Channel { ring, level: -2.0 })
            .collect();
        let mut canvas = Canvas::default();
        let place = canvas.buffer("water");
        for index in 0..channels.len() {
            river(&mut canvas, place, place, &channels, index).unwrap();
        }
        let counted = 2 * (1 + 2 + 3);
        assert_eq!(canvas.count_strips(MOST_STRIPS - counted), Ok(()));
        assert!(canvas.count_strips(1).is_err());
    }
}

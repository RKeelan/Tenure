//! A deterministic sequence of numbers and random shapes for the geometry tests.

use super::{Point, cross};

/// SplitMix64: a fixed sequence for a given seed, the same on every platform.
pub struct Sequence(u64);

impl Sequence {
    pub fn new(seed: u64) -> Sequence {
        Sequence(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `lo..=hi`. The slight bias of the modulus does not matter to the tests.
    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        let span = (i64::from(hi) - i64::from(lo) + 1) as u64;
        (i64::from(lo) + (self.next_u64() % span) as i64) as i32
    }

    pub fn point(&mut self, lo: i32, hi: i32) -> Point {
        Point::new(self.range(lo, hi), self.range(lo, hi))
    }
}

/// Which half-turn around the origin a nonzero offset falls in: 0 for angles in [0, π), 1 for
/// [π, 2π).
fn half(p: Point) -> u8 {
    u8::from(p.y < 0 || (p.y == 0 && p.x < 0))
}

/// A random simple ring, counter-clockwise and star-shaped about `centre`, which lies strictly
/// inside it. Its vertices are sorted by angle with exact comparisons, and no two share an angle,
/// so the ring is usually concave, with reflex vertices, and never self-intersecting.
pub fn star_ring(seq: &mut Sequence, centre: Point, radius: i32, count: usize) -> Vec<Point> {
    let origin = Point::new(0, 0);
    loop {
        let mut offsets: Vec<Point> = Vec::new();
        while offsets.len() < count {
            let p = seq.point(-radius, radius);
            if p == origin {
                continue;
            }
            // Reject a second offset on the same ray from the centre.
            if offsets
                .iter()
                .any(|&q| half(q) == half(p) && cross(origin, q, p) == 0)
            {
                continue;
            }
            offsets.push(p);
        }
        offsets.sort_by(|&a, &b| {
            half(a)
                .cmp(&half(b))
                .then_with(|| 0.cmp(&cross(origin, a, b)))
        });
        // The centre must be strictly inside: every turn between consecutive offsets is less than
        // a half-turn.
        let n = offsets.len();
        if (0..n).all(|i| cross(origin, offsets[i], offsets[(i + 1) % n]) > 0) {
            return offsets
                .iter()
                .map(|o| Point::new(centre.x + o.x, centre.y + o.y))
                .collect();
        }
    }
}

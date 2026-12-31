//! The banks of rivers, and where rivers meet.
//!
//! The functions need the rings of rivers to be anticlockwise, as `prepare.ts` makes them. Others
//! are drawn, but wrongly.

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, area, at, clip, cross, cut, dot, edge, greatest, least, length, shift, sub, unit,
};

use crate::{check_outline, faulty};

/// The elevation of level ground, just below the paving
pub const GRADE: f64 = -0.04;

/// The most pieces that a bank, a strip of water or the walls at the ends of a river can be cut
/// into where rivers meet. Real ones have a few, but rings that cross themselves can double the
/// number with each river.
const MOST_PIECES: usize = 10_000;

pub(crate) fn check_pieces(count: usize) -> Result<(), Failure> {
    if count > MOST_PIECES {
        return Err(faulty("Too many pieces of a river"));
    }
    Ok(())
}

/// A straight stretch of river. The first and third sides of its ring are the tops of its banks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Channel<'a> {
    pub ring: &'a [Point],
    /// The elevation of the water
    pub level: f64,
}

impl Channel<'_> {
    /// The first corner of the ring, the second and the fourth
    pub(crate) fn corners(&self) -> Result<[Point; 3], Failure> {
        check_outline(self.ring)?;
        match *self.ring {
            [a, b, _, d, ..] => Ok([a, b, d]),
            _ => Err(faulty("Missing river corners")),
        }
    }
}

/// One of the two banks of a channel, which slopes from the top to the edge of the water
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bank {
    pub ring: [Point; 4],
    /// -1 for the bank along the first side of the channel's ring, and 1 for the one along the
    /// third
    pub side: f64,
    /// The direction from the first side to the third
    pub normal: Point,
    /// The width of the bank
    pub run: f64,
    /// A point on the first side, and how far the top of the bank is from there
    start: Point,
    crest: f64,
    level: f64,
}

impl Bank {
    /// How far down the bank a point is, from 0 at the top to 1 at the water
    pub fn fall(&self, p: Point) -> f64 {
        (dot(sub(p, self.start), self.normal) - self.crest).abs() / self.run
    }

    /// The elevation of the bank at a point
    pub fn height(&self, p: Point) -> f64 {
        GRADE + (self.level - GRADE) * self.fall(p)
    }
}

/// The two banks of a channel. The ring has to have at least four corners.
pub fn banks(channel: &Channel) -> Result<[Bank; 2], Failure> {
    let [a, b, d] = channel.corners()?;
    let across = sub(d, a);
    let width = length(across);
    let normal = unit(across);
    let run = least(4.0, width / 3.0);
    Ok([-1.0, 1.0].map(|side| {
        let crest = if side == 1.0 { width } else { 0.0 };
        let toe = crest - side * run;
        let (near, far) = (least(crest, toe), greatest(crest, toe));
        Bank {
            ring: [
                shift(a, normal, near),
                shift(b, normal, near),
                shift(b, normal, far),
                shift(a, normal, far),
            ],
            side,
            normal,
            run,
            start: a,
            crest,
            level: channel.level,
        }
    }))
}

pub(crate) fn channel<'c, 'a>(
    channels: &'c [Channel<'a>],
    index: usize,
) -> Result<&'c Channel<'a>, Failure> {
    channels.get(index).ok_or_else(|| faulty("Unknown river"))
}

/// Cuts the pieces of a surface where a hole is. The hole has as many corners as an outline can
/// have, and a piece is cut into no more pieces than that. They are counted after each piece, so
/// that they never take up much more memory than the limit allows.
pub(crate) fn open(
    pieces: impl IntoIterator<Item = Vec<Point>>,
    hole: &[Point],
) -> Result<Vec<Vec<Point>>, Failure> {
    let mut next = Vec::new();
    for piece in pieces {
        next.extend(cut(&[piece], hole));
        check_pieces(next.len())?;
    }
    Ok(next)
}

/// A bank, or the water between the two
enum Strip {
    Bank(Bank),
    Water { ring: [Point; 4], level: f64 },
}

impl Strip {
    fn ring(&self) -> &[Point; 4] {
        match self {
            Strip::Bank(bank) => &bank.ring,
            Strip::Water { ring, .. } => ring,
        }
    }

    fn height(&self, p: Point) -> f64 {
        match self {
            Strip::Bank(bank) => bank.height(p),
            Strip::Water { level, .. } => *level,
        }
    }
}

/// The banks and the water between them, which together cover a channel
fn profile(channel: &Channel) -> Result<[Strip; 3], Failure> {
    let [low, high] = banks(channel)?;
    let water = Strip::Water {
        ring: [low.ring[3], low.ring[2], high.ring[1], high.ring[0]],
        level: channel.level,
    };
    Ok([Strip::Bank(low), water, Strip::Bank(high)])
}

/// A bank, and the convex pieces of it that show
#[derive(Clone, Debug, PartialEq)]
pub struct OpenBank {
    pub bank: Bank,
    pub pieces: Vec<Vec<Point>>,
}

/// The two banks of one of a town's channels. Where channels overlap, the surface is the lowest of
/// their profiles, so that the banks meet in a line instead of ending in the air.
pub fn open_banks(channels: &[Channel], index: usize) -> Result<[OpenBank; 2], Failure> {
    let [low, high] = banks(channel(channels, index)?)?;
    let others = channels.iter().enumerate().filter(|&(i, _)| i != index);
    let others = others
        .map(|(_, other)| Ok((other.ring, profile(other)?)))
        .collect::<Result<Vec<_>, Failure>>()?;
    let open = |bank: Bank| -> Result<_, Failure> {
        let mut pieces = vec![bank.ring.to_vec()];
        for (ring, strips) in &others {
            let mut next = Vec::new();
            for piece in pieces {
                next.extend(cut(std::slice::from_ref(&piece), ring));
                for strip in strips {
                    let inside = within(&piece, strip.ring());
                    let lower = clip(&inside, |p| strip.height(p) - bank.height(p));
                    if lower.len() > 2 && area(&lower) > 1e-9 {
                        next.push(lower);
                    }
                }
                check_pieces(next.len())?;
            }
            pieces = next;
        }
        Ok(OpenBank { bank, pieces })
    };
    Ok([open(low)?, open(high)?])
}

/// The areas where the water of one of a town's channels gives way to another's. It stops where the
/// bank of a lower channel falls below it, and is drawn once where channels are level.
pub fn yielding(channels: &[Channel], index: usize) -> Result<Vec<Vec<Point>>, Failure> {
    let level = channel(channels, index)?.level;
    let mut sheets = Vec::new();
    for (i, other) in channels.iter().enumerate() {
        if i == index || other.level > level {
            continue;
        }
        if other.level == level {
            if i < index {
                sheets.push(other.ring.to_vec());
            }
            continue;
        }
        let [a, b, d] = other.corners()?;
        let [Bank { normal, run, .. }, _] = banks(other)?;
        // How far from the top the bank passes this water
        let drop = (GRADE - level) / (GRADE - other.level);
        let inset = run * greatest(0.0, drop);
        let far = length(sub(d, a)) - inset;
        sheets.push(vec![
            shift(a, normal, inset),
            shift(b, normal, inset),
            shift(b, normal, far),
            shift(a, normal, far),
        ]);
    }
    Ok(sheets)
}

/// The part of a convex ring that is inside another. Both are anticlockwise.
fn within(piece: &[Point], ring: &[Point]) -> Vec<Point> {
    let mut rest = piece.to_vec();
    for (i, &p) in ring.iter().enumerate() {
        let axis = unit(edge(ring, i));
        rest = clip(&rest, |q| cross(axis, sub(q, p)));
    }
    rest
}

/// A wall from the water up to the ground that ends a river
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    pub p: Point,
    pub q: Point,
    /// The elevation of the top at `p` and at `q`
    pub top: [f64; 2],
}

impl Wall {
    /// The stretch between two shares of the way from `p` to `q`
    fn part(&self, from: f64, to: f64) -> Self {
        let d = sub(self.q, self.p);
        let [s, t] = self.top;
        Self {
            p: shift(self.p, d, from),
            q: shift(self.p, d, to),
            top: [s + (t - s) * from, s + (t - s) * to],
        }
    }
}

/// The walls that close a channel where its surveyed line stops. Each gives the top of the ground
/// beyond, which can be the bank or the water of another channel.
pub fn end_walls(channel: &Channel, others: &[Channel]) -> Result<Vec<Wall>, Failure> {
    let &Channel { ring, level } = channel;
    if level >= GRADE {
        return Ok(Vec::new());
    }
    if ring.is_empty() {
        return Err(faulty("Empty sequence"));
    }
    let end = |p, q| Wall {
        p: *at(ring, p),
        q: *at(ring, q),
        top: [GRADE; 2],
    };
    let mut walls = vec![end(0, 3), end(2, 1)];
    for other in others {
        let mut next = Vec::new();
        for wall in walls {
            let [from, to] = overlap(&wall, other.ring);
            if to <= from {
                next.push(wall.part(0.0, 1.0));
                continue;
            }
            next.push(wall.part(0.0, from));
            for strip in profile(other)? {
                let [u, v] = overlap(&wall, strip.ring());
                if v <= u {
                    continue;
                }
                let Wall { p, q, top: [s, t] } = wall.part(u, v);
                let top = [least(s, strip.height(p)), least(t, strip.height(q))];
                next.push(Wall { p, q, top });
            }
            next.push(wall.part(to, 1.0));
        }
        check_pieces(next.len())?;
        walls = next;
    }
    let above = walls.into_iter().map(|wall| above_water(wall, level));
    let seen = above.filter(|&Wall { p, q, top: [s, t] }| {
        length(sub(q, p)) > 1e-3 && greatest(s, t) > level + 1e-6
    });
    Ok(seen.collect())
}

/// The part of a wall up to where the ground beyond it falls below the water
fn above_water(wall: Wall, level: f64) -> Wall {
    let Wall { p, q, top: [s, t] } = wall;
    let meeting = shift(p, sub(q, p), (level - s) / (t - s));
    if s > level && t < level {
        Wall {
            q: meeting,
            top: [s, level],
            ..wall
        }
    } else if s < level && t > level {
        Wall {
            p: meeting,
            top: [level, t],
            ..wall
        }
    } else {
        wall
    }
}

/// The part of a wall inside a convex anticlockwise ring, as shares of the way from `p` to `q`
fn overlap(&Wall { p: a, q: b, .. }: &Wall, ring: &[Point]) -> [f64; 2] {
    let d = sub(b, a);
    let (mut from, mut to) = (0.0, 1.0);
    for (i, &p) in ring.iter().enumerate() {
        let axis = unit(edge(ring, i));
        let (start, rate) = (cross(axis, sub(a, p)), cross(axis, d));
        if rate.abs() < 1e-9 {
            if start < -1e-6 {
                return [0.0, 0.0];
            }
        } else if rate > 0.0 {
            from = greatest(from, -start / rate);
        } else {
            to = least(to, -start / rate);
        }
    }
    [from, to]
}
